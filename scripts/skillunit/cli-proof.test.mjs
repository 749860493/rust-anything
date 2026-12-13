import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { unit } from 'skillunit/node-test';

const here = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(here, '../..');

function readSrc(rel) {
  return fs.readFileSync(path.join(repoRoot, rel), 'utf8');
}

const mainRs = readSrc('src/main.rs');
const explainRs = readSrc('src/explain.rs');
const recordingRs = readSrc('src/recording.rs');
const fromTestsRs = readSrc('src/from_tests.rs');
const codegenBatchRs = readSrc('src/codegen_batch.rs');
const enableRs = readSrc('src/enable.rs');
const appCaptureRs = readSrc('src/app_capture.rs');
const appShadowRs = readSrc('src/app_shadow.rs');
const phpRs = readSrc('src/lang/php.rs');

function extractBraceBlock(src, openIdx) {
  let i = src.indexOf('{', openIdx);
  if (i === -1) throw new Error('missing opening brace');
  let depth = 1;
  const bodyStart = i + 1;
  i++;
  while (i < src.length && depth > 0) {
    if (src[i] === '{') depth++;
    else if (src[i] === '}') depth--;
    i++;
  }
  return src.slice(bodyStart, i - 1);
}

function parseSubcommandFlags(src, enumName) {
  const re = new RegExp(`#\\[derive\\(Subcommand\\)\\][\\s\\S]*?(?:pub\\s+)?enum\\s+${enumName}\\s*\\{`);
  const m = re.exec(src);
  if (!m) throw new Error(`enum ${enumName} not found`);
  const body = extractBraceBlock(src, m.index + m[0].length - 1);
  const variants = new Map();
  let cur = '';
  let bd = 0;
  let pd = 0;
  const chunks = [];
  for (const ch of body) {
    if (ch === '{') bd++;
    else if (ch === '}') bd--;
    else if (ch === '(') pd++;
    else if (ch === ')') pd--;
    if (ch === ',' && bd === 0 && pd === 0) {
      chunks.push(cur);
      cur = '';
    } else {
      cur += ch;
    }
  }
  if (cur.trim()) chunks.push(cur);

  for (const chunk of chunks) {
    const vm = chunk.match(/(?:^|\n)\s*([A-Z]\w*)\s*(?:\{([\s\S]*)\}|\(([^)]*)\))?\s*$/);
    if (!vm) continue;
    const kebab = vm[1].replace(/([a-z0-9])([A-Z])/g, '$1-$2').toLowerCase();
    const flags = new Map();
    let pending = '';
    let argParenDepth = 0;
    for (const line of (vm[2] || '').split('\n')) {
      const t = line.trim();
      if (argParenDepth > 0 || t.startsWith('#[arg(')) {
        pending += ' ' + t;
        for (const ch of t) {
          if (ch === '(') argParenDepth++;
          else if (ch === ')') argParenDepth--;
        }
      } else if (pending && !t.startsWith('///') && !t.startsWith('#[') && t.includes(':')) {
        const fm = t.match(/^(\w+)\s*:/);
        if (fm) {
          const le = pending.match(/long\s*=\s*"([^"]+)"/);
          const name = le ? `--${le[1]}` : /\blong\b/.test(pending) ? `--${fm[1].replace(/_/g, '-')}` : null;
          if (name) flags.set(name, pending);
        }
        pending = '';
      } else if (!t.startsWith('///') && !t.startsWith('#[')) {
        pending = '';
      }
    }
    variants.set(kebab, flags);
  }
  return variants;
}

const topCmds = parseSubcommandFlags(mainRs, 'Cmd');
const appCmds = parseSubcommandFlags(mainRs, 'AppCmd');
const explainCmds = parseSubcommandFlags(explainRs, 'Cmd');

function requireFlags(cmdMap, cmd, names) {
  const flags = cmdMap.get(cmd);
  assert.ok(flags, `missing subcommand ${cmd}`);
  for (const f of names) {
    assert.ok(flags.has(f), `${cmd} missing flag ${f}`);
  }
  return flags;
}

unit('cli-explain-topics', { target: 'SKILL.md' }, (u) => {
  assert.ok(explainCmds.has('brief') && explainCmds.has('explain'));
  const topicMatch = explainRs.match(/pub enum Topic\s*\{([\s\S]*?)\}/);
  assert.ok(topicMatch, 'Topic enum not found in src/explain.rs');
  const topics = [...topicMatch[1].matchAll(/^\s*([A-Z][A-Za-z0-9]*),/gm)].map((m) => m[1].toLowerCase());
  assert.deepEqual(topics, ['inputs', 'messages', 'values', 'types', 'status', 'dev']);
  u.value(
    'Context is the scarcest resource of a long port. Before `cat`-ing a unit\'s source or reading ' +
      'rust-anything\'s own code, ask the CLI: `rust-anything brief <crate>` prints a bridged unit\'s ' +
      'exports, signatures, files, recording and last diff in one screen, and `rust-anything explain ' +
      '<topic>` answers from the docs in a few KB (`inputs`: what each type draws; `messages`; `values`: ' +
      'the recording\'s markers; `types <lang>`; `status <lang>`: what works for one language; `dev`).',
  );
});

unit('cli-go-flags', { target: 'SKILL.md' }, (u) => {
  const flags = requireFlags(topCmds, 'go', ['--agent', '--function', '--rounds', '--stop-on-repeat', '--min-cases']);
  assert.match(flags.get('--stop-on-repeat'), /requires\s*=\s*"agent"/);
  u.value(
    'You are the agent: port only that function, and do not pass `--agent` (that hands ' +
      'the port to another agent process, with `--rounds` turns and `--stop-on-repeat` to halt after two ' +
      'identical full replay failures).',
  );
});

unit('cli-profile-hotpath', { target: 'SKILL.md' }, (u) => {
  const flags = requireFlags(topCmds, 'profile', ['--hotpath', '--lang']);
  assert.match(flags.get('--hotpath'), /conflicts_with_all\s*=\s*\["lang",\s*"command"\]/);
  u.value(
    'To time every function inside an existing Rust port instead, run `rust-anything profile --hotpath ' +
      '<crate>` (conflicts with `--lang` and a workload command).',
  );
});

unit('cli-record-options', { target: 'SKILL.md' }, (u) => {
  requireFlags(topCmds, 'record', ['--from-tests', '--sandbox', '--pin-clock', '--no-pin-clock']);
  requireFlags(topCmds, 'bridge', ['--as-json']);
  assert.match(fromTestsRs, /Lang::Ts/);
  assert.match(fromTestsRs, /Lang::Python/);
  assert.match(fromTestsRs, /Lang::Ruby/);
  assert.match(fromTestsRs, /--sandbox[\s\S]{0,120}--from-tests/);
  assert.match(fromTestsRs, /def self\.data\?/);
  u.value(
    '- If the original has tests, record their calls too: `record <crate> --from-tests -- npx jest` ' +
      '(TS/JS, any runner), `-- pytest` (Python) or `-- bundle exec rspec` (Ruby, any runner). Calls the ' +
      'suite makes to the unit\'s exported functions become cases (in Ruby, calls with non-data arguments ' +
      'such as `Object.new` are skipped); the source is restored afterwards. `--sandbox` isolates the ' +
      'original during recording (no network, read-only repo, CPU limit), but does not combine with ' +
      '`--from-tests`. Use `--pin-clock` (`--no-pin-clock` to undo) on TS/JS napi and Python crates when ' +
      'results depend on the clock or random numbers, and `bridge --as-json <TYPE_PARAM>` on TS/JS units ' +
      'to bridge a generic data parameter as JSON instead of keeping the export in TS.',
  );
});

unit('cli-error-matching', { target: 'SKILL.md' }, (u) => {
  const byTextMatch = recordingRs.match(/pub fn by_text\([^)]*\)\s*->\s*bool\s*\{([\s\S]*?)\}/);
  assert.ok(byTextMatch, 'recording::by_text not found');
  assert.match(byTextMatch[1], /Lang::Go/);
  assert.match(byTextMatch[1], /Lang::C\b/);
  assert.match(byTextMatch[1], /Lang::Swift/);
  requireFlags(topCmds, 'record', ['--messages', '--no-messages']);
  u.value(
    'Go, C and Swift compare the text on every case, the other languages under `record --messages` ' +
      'and in the shadow module; a case that fails only on the text is labelled `error wording only`.',
  );
});

unit('cli-batch-types', { target: 'SKILL.md' }, (u) => {
  requireFlags(topCmds, 'bridge', ['--batch']);
  const refreshFlags = requireFlags(topCmds, 'refresh', ['--batch', '--no-batch']);
  assert.match(refreshFlags.get('--no-batch'), /conflicts_with\s*=\s*"batch"/);
  assert.match(codegenBatchRs, /const RESULTS:\s*&\[&str\]\s*=\s*&\["f64",\s*"i64",\s*"bool",\s*"String",\s*"Vec<u16>"\]/);
  u.value(
    '- Items and other arguments: numbers, booleans and strings (Ruby: any value); results: numbers, ' +
      'booleans, strings or `Vec<u16>` (napi). Not for C, PHP, C#, PowerShell or Swift: `bridge --batch` ' +
      'refuses them.',
  );
});

unit('cli-enable-flags', { target: 'SKILL.md' }, (u) => {
  const flags = requireFlags(topCmds, 'enable', ['--only', '--partial', '--force']);
  assert.match(flags.get('--partial'), /conflicts_with_all\s*=\s*\["only",\s*"force"\]/);
  assert.match(enableRs, /manifest\.language == Lang::Powershell && chosen\.len\(\) < manifest\.exports\.len\(\)/);
  u.value(
    'For TS/JS, Python and PowerShell, `rust-anything enable <crate>` switches a gated unit on in place ' +
      'instead: one marked block in the original files rebinds its functions to Rust for every caller. For ' +
      'TS/JS and Python, `--only <fn>` switches on selected exports and `--partial` switches on only the ' +
      'functions whose recorded cases all match (conflicts with `--only` and `--force`; PowerShell refuses ' +
      'subset enabling because dot-sourcing rebinds every function in the file).',
  );
});

unit('cli-contract', { target: 'SKILL.md', values: { bits: 256 } }, (u) => {
  requireFlags(topCmds, 'contract', ['--check', '--json']);
  u.value(
    'To verify a recording and its built Rust bridge independently with no accepted differences, run ' +
      '`rust-anything contract <crate>` to print the recording\'s SHA-256 digest and ' +
      '`rust-anything contract <crate> --check <SHA256>` against the built port.',
  );
});

unit('cli-app-record', { target: 'whole-app.md', values: { passRate: 100, errorStatus: 400 } }, (u) => {
  const flags = requireFlags(appCmds, 'record', [
    '--inputs',
    '--no-traps',
    '--normalize',
    '--fresh',
    '--no-fresh',
    '--stderr',
    '--sandbox',
    '--http',
    '--port',
    '--arg',
    '--ready',
    '--ready-timeout',
    '--error-bodies',
    '--effects',
    '--effect-env',
    '--effect-response',
    '--db-reset',
    '--db-dump',
  ]);
  assert.match(flags.get('--stderr'), /\["exact",\s*"status-only"\]/);
  assert.match(flags.get('--error-bodies'), /\["exact",\s*"status-only"\]/);
  u.value(
    '`rust-anything app record <repo> -- <command that runs the original>` does all of this: the ' +
      'app\'s documented examples, `--inputs` for the tests, workloads and error paths you collect, the ' +
      'traps (`--no-traps` skips them), two runs, `--normalize` for named noise, `--fresh <path>` to copy ' +
      'a snapshot of repository files into a clean working directory before every case for CLIs or before ' +
      'each server start for `--http` servers (`--no-fresh` clears it), `--stderr` (`exact` or ' +
      '`status-only`) for failing CLI stderr, and `--sandbox` to isolate the original. A CLI\'s cases are ' +
      'trycmd files in `rust/app-cases/`. For a server add `--http`: the command starts it, taking its port ' +
      'from `PORT` or `{port}` (`--port` if it is fixed, `--arg` for extra server arguments, `--ready "GET ' +
      '/health"` and `--ready-timeout` for startup readiness, `--error-bodies` accepting `exact` (default) ' +
      'or `status-only` for status 400 and above), and requests come from `curl` lines in its docs and ' +
      '`--inputs` (`{"method", "path", "headers", "body"}`), stored in `rust/app-cases/http/`. If the ' +
      'app sends email, calls webhooks or APIs, or writes a database, record those too: `--effects ' +
      'http,smtp` (and `--effect-env VAR=KIND` for its own URL or mail settings, `--effect-response` for ' +
      'canned HTTP sink replies), `--db-reset` and `--db-dump` for the database. Ask the user for the ' +
      'reset and dump commands when the database is not a local file. Then `rust-anything app replay ' +
      '<repo>`: the original must pass 100%.',
  );
});

unit('cli-app-shadow-sampling', { target: 'whole-app.md' }, (u) => {
  requireFlags(appCmds, 'shadow', [
    '--build',
    '--listen',
    '--upstream',
    '--path-prefix',
    '--sample-every',
    '--requests',
    '--keep',
  ]);
  assert.match(appShadowRs, /matches!\(req\.method\.as_str\(\),\s*"GET"\s*\|\s*"HEAD"\s*\|\s*"OPTIONS"\)/);
  u.value(
    'Limit `app shadow` traffic with `--path-prefix /v1`, `--sample-every <N>` and `--requests <N>`: ' +
      'enabling `--path-prefix` or `--sample-every` restricts build comparison to read-only `GET`, `HEAD` ' +
      'and `OPTIONS` requests.',
  );
});

unit('cli-app-capture-inspect', { target: 'whole-app.md' }, (u) => {
  requireFlags(appCmds, 'capture', ['--upstream', '--out', '--listen', '--requests', '--timeout', '--save-cases', '--json']);
  const inspectFlags = requireFlags(appCmds, 'inspect', [
    '--method',
    '--status',
    '--min-ms',
    '--limit',
    '--show-case',
    '--json',
  ]);
  assert.match(
    inspectFlags.get('--show-case'),
    /conflicts_with_all\s*=\s*\["method",\s*"status",\s*"min_ms",\s*"limit"\]/,
  );
  assert.match(appCaptureRs, /TcpListener::bind\(\("127\.0\.0\.1",\s*opts\.listen\)\)/);
  assert.match(appCaptureRs, /progress\(Event::Listening\(addr\)\)/);
  u.value(
    'To capture traffic from a single running local HTTP server before there is a second build, run ' +
      '`rust-anything app capture --upstream <IP:PORT> --out <dir>` (pass `--listen <port>` to pick a ' +
      'fixed port; otherwise it binds a free loopback port and prints the listener address to stderr). ' +
      'Send client traffic to that capture listener address — not directly to the upstream — so requests ' +
      'are forwarded and logged (metadata-only `trace.jsonl` by default; `--save-cases` saves plaintext ' +
      'replay fixtures for synthetic traffic). Then review the capture offline with `rust-anything app ' +
      'inspect <dir>` (`--method`, `--status`, `--min-ms`, `--limit`, or `--show-case <N>`, which conflicts ' +
      'with those filter flags).',
  );
});

unit('lang-php-static-classes', { target: 'languages/php.md' }, (u) => {
  assert.match(phpRs, /fn class_reason/);
  assert.match(phpRs, /fn file_class_reason/);
  assert.match(phpRs, /is_public_static/);
  assert.match(phpRs, /public \|\| constructor/);
  assert.match(phpRs, /one method that cannot cross the bridge/);
  u.value(
    'The bridge is a JSON dispatcher over PHP\'s FFI extension: a unit\'s top-level functions (and ' +
      '`public static` methods of a single-declaration `final` class in a file with no top-level code such ' +
      'as `require` or `define`, and with no public instance methods, non-public `__construct`, static or ' +
      'public properties, public constants, inheritance, interfaces or trait `use`) with scalar, string, ' +
      'list and assoc-array parameters, and parameters taken by reference (`int &$n`), which the port takes ' +
      'as `&mut`. Classes are bridged whole: a single unsupported static method (for example, one taking a ' +
      '`callable`) keeps the entire class in PHP, even if `--keep` is used. Other classes, instance ' +
      'methods, `callable` and class parameters, `...$args` and generators stay in PHP.',
  );
});

unit('lang-swift-no-messages', { target: 'languages/swift.md' }, (u) => {
  assert.match(recordingRs, /record --no-messages` compares the type and enum case only/);
  assert.match(explainRs, /Lang::Swift if m\.no_messages => "errors by type and enum case"/);
  u.value('`diff` compares the type and the text (`record --no-messages` compares the type and enum case).');
});

unit('lang-ruby-from-tests', { target: 'languages/ruby.md' }, (u) => {
  assert.match(fromTestsRs, /Lang::Ruby/);
  assert.match(mainRs, /"kwargs": \{\.\.\.\}` for Python[\s\S]{0,60}and Ruby/);
  u.value(
    'Record calls from an existing test suite with `record <crate> --from-tests -- bundle exec rspec` ' +
      '(any runner), and pass keyword arguments in `--inputs` via `"kwargs": {...}`.',
  );
});
