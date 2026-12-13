// Run with node --test scripts/skillunit/cli-proof.test.mjs. No installs or network.
// tests/cli_help.rs checks the help snapshot against the binary. Use those option
// declarations here, including flattened clap arguments, without parsing Rust syntax.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const read = (file) => readFileSync(new URL(`../../${file}`, import.meta.url), 'utf8');
const { commands } = JSON.parse(read('website/content/cli-help.json'));
const help = new Map(commands.map(({ command, help }) => [command, help]));
const skill = 'SKILL.md';
const app = 'whole-app.md';

function unit(id, file, requirements, check) {
  test(id, () => {
    const source = read(`skills/rust-anything/${file}`);
    const start = `<!-- skillunit:start ${id} -->`;
    const end = `<!-- skillunit:end ${id} -->`;
    assert.equal(source.split(start).length, 2, `${file}: expected one ${start}`);
    assert.equal(source.split(end).length, 2, `${file}: expected one ${end}`);
    const text = source.slice(source.indexOf(start) + start.length, source.indexOf(end))
      .trim().replace(/\s+/g, ' ');
    assert.ok(text && !text.includes('<!-- skillunit:'), `${file}: invalid block ${id}`);
    const allowed = new Set();
    for (const [command, flags] of Object.entries(requirements)) {
      assert.ok(help.has(command), `unknown command ${command}`);
      const options = new Set(Array.from(
        help.get(command).matchAll(/^(?: +-[\w], | +)(--[a-z0-9-]+)\b/gm),
        (match) => match[1],
      ));
      for (const flag of flags) {
        assert.ok(options.has(flag), `${command} missing ${flag}`);
        allowed.add(flag);
      }
    }
    // Check both directions. Bare flags in the guide (e.g. --partial) also count.
    assert.deepEqual(new Set(text.match(/--[a-z][a-z0-9-]*/g) ?? []), allowed);
    check(text);
  });
}

unit('cli-explain-topics', skill, { brief: [], explain: [] }, (text) => {
  assert.ok(text.includes('rust-anything brief') && text.includes('rust-anything explain'));
  const topics = [...help.get('explain').matchAll(/^ +- ([a-z]+):/gm)].map((m) => m[1]);
  assert.deepEqual(topics, ['inputs', 'messages', 'values', 'types', 'status', 'dev']);
  for (const topic of topics) assert.ok(text.includes('`' + topic), `missing topic ${topic}`);
});

unit('cli-go-flags', skill, { go: ['--agent', '--rounds', '--stop-on-repeat'] }, (text) => {
  assert.match(text, /two identical full replay failures/);
  assert.match(read('src/main.rs'), /requires\s*=\s*"agent"\)\]\s*stop_on_repeat:/);
});

unit('cli-profile-hotpath', skill, { profile: ['--hotpath', '--lang'] }, (text) => {
  assert.match(text, /without `--lang` or a workload/);
  assert.match(read('src/main.rs'), /conflicts_with_all\s*=\s*\["lang",\s*"command"\]/);
});

unit('cli-verification', skill, {
  next: ['--json'], coverage: ['--interval'], confidence: ['--json'], mutate: ['--limit', '--variant'],
}, (text) => {
  for (const name of ['next', 'coverage', 'confidence', 'mutate']) {
    assert.ok(text.includes(`rust-anything ${name} <crate>`));
    assert.ok(read('src/mcp.rs').includes(`"name": "${name}"`));
  }
  assert.match(text, /review_required/);
  assert.match(text, /trusted JS\/TS N-API/);
  assert.match(text, /CLI also accepts `--variant/);
});

unit('cli-record-options', skill, {
  record: ['--from-tests', '--sandbox', '--pin-clock', '--no-pin-clock'], bridge: ['--as-json'],
}, (text) => {
  const fromTests = read('src/from_tests.rs');
  for (const language of ['Ts', 'Python', 'Ruby']) assert.ok(fromTests.includes(`Lang::${language}`));
  assert.match(fromTests, /--sandbox[\s\S]{0,120}--from-tests/);
  assert.match(fromTests, /def self\.data\?/);
  const limit = fromTests.match(/const PER_FUNCTION: usize = ([\d_]+);/);
  assert.ok(limit, 'test sampling limit missing');
  const bound = Number(limit[1].replaceAll('_', '')).toLocaleString('en-US');
  assert.ok(text.includes(`up to ${bound} calls per exported function`));
  assert.match(text, /Date\.now\(\).*Math\.random\(\)/);
  assert.match(text, /time\.time\(\).*Pass other sources.*time\.monotonic\(\)/);
});

unit('cli-error-matching', skill, { record: ['--messages', '--no-messages'] }, (text) => {
  assert.match(read('src/recording.rs'), /pub fn by_text\([^}]+Lang::Go[^}]+Lang::C\b[^}]+Lang::Swift/);
  assert.match(text, /Go, C and Swift compare error text by default/);
  assert.match(text, /--no-messages.*sentinels.*Swift.*parse/);
});

unit('cli-batch-types', skill, { bridge: ['--batch'] }, (text) => {
  assert.match(read('src/codegen_batch.rs'), /const RESULTS:[^;]*"Vec<u16>"/);
  assert.match(text, /N-API can return `Vec<u16>`/);
});

unit('cli-enable-flags', skill, { enable: ['--only', '--partial', '--force'] }, (text) => {
  assert.match(read('src/main.rs'), /conflicts_with_all\s*=\s*\["only",\s*"force"\]/);
  assert.match(read('src/enable.rs'), /manifest\.language == Lang::Powershell && chosen\.len\(\) < manifest\.exports\.len\(\)/);
  assert.match(text, /PowerShell refuses a subset/);
});

unit('cli-contract', skill, { contract: ['--check'] }, (text) => {
  assert.match(text, /SHA-256.*no accepted differences/);
});

unit('cli-app-record', app, {
  'app record': ['--inputs', '--no-traps', '--normalize', '--fresh', '--no-fresh', '--stderr',
    '--sandbox', '--http', '--port', '--arg', '--ready', '--ready-timeout', '--error-bodies',
    '--effects', '--effect-env', '--effect-response', '--db-reset', '--db-dump'],
  'app replay': [],
}, (text) => {
  assert.match(text, /On Linux, `--sandbox` cannot run with `--http` or `--effects`/);
  assert.match(text, /HTTP status 400.*exact.*status-only/);
  assert.match(text, /original passes 100%/);
});

unit('cli-app-shadow-sampling', app, {
  'app shadow': ['--path-prefix', '--sample-every', '--requests'],
}, (text) => {
  assert.match(read('src/app_shadow.rs'), /matches!\(req\.method\.as_str\(\),\s*"GET"\s*\|\s*"HEAD"\s*\|\s*"OPTIONS"\)/);
  assert.match(text, /parsed requests, including those excluded from comparison/);
});

unit('cli-app-capture-inspect', app, {
  'app capture': ['--upstream', '--out', '--listen', '--save-cases'],
  'app inspect': ['--method', '--status', '--min-ms', '--limit', '--show-case'],
}, (text) => {
  assert.match(read('src/app_capture.rs'), /TcpListener::bind\(\("127\.0\.0\.1",\s*opts\.listen\)\)/);
  assert.match(text, /listener address printed on stderr/);
  assert.match(text, /--show-case.*without those filters.*saved with `--save-cases`/);
});

unit('lang-php-static-classes', 'languages/php.md', { bridge: ['--keep'] }, (text) => {
  const php = read('src/lang/php.rs');
  assert.match(php, /fn is_public_static/);
  assert.match(php, /public \|\| constructor/);
  assert.match(text, /unsupported public static method keeps the entire class/);
  assert.match(text, /Private and protected helpers.*wrapper omits them/);
});

unit('lang-swift-no-messages', 'languages/swift.md', { record: ['--no-messages'] }, (text) => {
  assert.match(read('src/harness_swift.rs'), /case\(expected\)\.is_none_or/);
  assert.match(text, /enum case it can parse from the recorded description/);
});

unit('lang-ruby-from-tests', 'languages/ruby.md', { record: ['--from-tests', '--inputs'] }, (text) => {
  assert.match(text, /bundle exec rspec.*"kwargs"/);
  assert.match(read('src/main.rs'), /"kwargs": \{\.\.\.\}` for Python[\s\S]{0,60}and Ruby/);
});
