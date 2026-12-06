import Navbar from '../../components/site/Navbar' with { island: 'load' }
import Footer from '../../components/site/Footer'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'
import { REPO_URL } from '../../lib/site'

const LOCALE = 'en'
const RW = `${REPO_URL}/blob/main/docs/real-world.md`

const PORTS = [
  {
    name: 'ESLint',
    what: 'The CLI with 90 rules, in front of ESLint 10.15.0',
    recorded:
      '10,585 CLI runs: 8,856 from ESLint’s own rule tests, 902 on real files, 555 linter-core runs and 272 traps, each run twice',
    result: '10,585/10,585 byte-identical (stdout, stderr, exit code) at 3.6% fallback; 10,204 runs answered fully in Rust',
    matched:
      'espree types a keyword used as a property name (a.if) as Identifier, except let, static and yield, which stay Keyword',
    href: `${RW}#eslint`,
  },
  {
    name: 'Prettier',
    what: 'Formatting for JS, TS, JSON, GraphQL, YAML, Markdown, CSS, SCSS and Less',
    recorded:
      '17,224 CLI cases: Prettier’s own format fixtures, the same fixtures with common options, real files from three repositories, config files and traps',
    result:
      '17,224/17,224 byte-identical at 7.9% fallback; 15,861 formatted fully in Rust. About 6M fuzzing runs then found about 75 more differences, now fixed or handed to Prettier',
    matched:
      'Prettier’s docs share subtrees, and propagateBreaks marks a shared group once for all its uses; the Rust doc keeps that identity',
    href: `${RW}#prettier`,
  },
  {
    name: 'json-server',
    what: 'A whole Node server, lifted to a pure Rust binary',
    recorded:
      '514 HTTP requests: every route and method, 29 malformed JSON bodies, /__proto__, bad escapes and 245 traps, each recorded twice',
    result: '514/514 on a 5.3 MB Rust binary at 0% fallback; six units pass gate',
    matched:
      'HEAD /posts runs the GET handler, then POST’s, and answers POST’s 400: tinyhttp matches every route again after each next()',
    href: '/docs/real-world/json-server',
  },
  {
    name: 'ffmpeg libavutil',
    what: '10 crates: adler32, base64, mathematics, avstring, rational, parseutils, CRC, MD5, SHA and murmur3',
    recorded:
      '226,447 calls from ffmpeg’s own test vectors and FATE references, plus integer limits, buffers one byte too small, and every hash input fed at ten chunk sizes',
    result: '226,447/226,447; gate passes on all 10 crates',
    matched:
      'A bug in ffmpeg itself: av_murmur3 gives a different digest when a 16-byte block is split across two calls. The port keeps it, since the bar is identical output',
    href: `${RW}#ffmpeg`,
  },
  {
    name: 'Fuse.js',
    what: 'Fuzzy search over string lists',
    recorded:
      '3,414 cases: titles from Fuse’s own fixtures, non-ASCII, emoji, patterns longer than 32 units, every option, and 149 wrong-typed options',
    result: '3,414/3,414 on the first build; the drop-in returns byte-identical results to Fuse on 360 searches',
    matched:
      'Bitap runs on 32-bit JS integers: 1 << 31 is negative, and (1 << 31) - 1 becomes 2147483647 at the next shift',
    href: '/docs/real-world/fuse-js',
  },
  {
    name: 'vercel/ms',
    what: 'A tiny duration parser and formatter',
    recorded: '975 cases: generated ones, traps, and 340 calls captured from its 167 Jest tests',
    result: '975/975',
    matched:
      'A /…/i regex without the u flag folds only ASCII, so with Rust’s regex "1 ſ" (long s) would have parsed as seconds',
    href: '/docs/real-world/vercel-ms',
  },
  {
    name: 'x18n',
    what: 'The case-study repository: fuzzyScore and the rest of packages/core',
    recorded: '2,000 cases for fuzzyScore; 9,582 across packages/core',
    result: 'The first port matched 198/200; after the fix 2,000/2,000, and every gate passes',
    matched: 'JS indexOf counts UTF-16 code units, so an emoji is two positions; the first port counted Rust chars',
    href: '/docs/real-world/x18n',
  },
] as const

const REFUSED = [
  ['A recorded case that does not match', 'Every case is replayed; one mismatch fails the gate, unless it is listed as a known diff'],
  ['Inputs nobody recorded', 'held-out: fresh inputs from a new seed, and recorded ones with one change, must match the original'],
  ['Expected answers written into the port', 'literals: no recorded value may appear in the Rust'],
  ['A port that calls the original', 'runtime and spawns: the port may not run the original, start another program or read the recording'],
  ['Stubs', 'Nothing unimplemented!, todo! or only a panic!'],
  ['A panic where the original returns an error', 'No unwrap, expect or panic! in a function whose original fails on purpose'],
  ['An edited recording', 'The recording must be unchanged since record wrote it, from an original that has not changed'],
  ['Deleted tests', 'No test or assertion removed since the last passing gate'],
] as const

export default function Verify() {
  const m = messages(LOCALE)
  return (
    <div className="min-h-screen bg-bg text-fg">
      <header className="sticky top-0 z-50 border-b border-line bg-bg/85 backdrop-blur-md">
        <Navbar currentPath="/verify" locale={LOCALE} ui={m.ui} nav={localizedNav(LOCALE)} />
      </header>
      <div className="px-5 pt-12 pb-20 sm:px-8">
        <main id="main-content" className="void-md mx-auto max-w-4xl" tabIndex={-1}>
          <h1>How each port is checked</h1>
          <p className="lead">
            Rust Anything does not ask whether the tests pass. It records what the original returns or throws, replays every
            recorded case against the Rust, and calls a port done only when all of them match and gate passes. This page
            shows what that meant for each port on this site.
          </p>

          <h2 id="tests">Tests passing is not the same behavior</h2>
          <p>
            Telling an agent to port until the tests pass stops at what the tests assert. A suite checks the cases someone
            thought to write down, and an agent can satisfy it in ways that change everything else: a different rounding, a
            string counted in characters instead of UTF-16 units, an error with another message. The tests stay green.
          </p>
          <p>
            A recording has no opinion about what matters. <code>record</code> runs the original on generated edge cases,
            traps (UTF-16, <code>-0</code>, <code>NaN</code>, 32-bit overflow, prototype names), your real inputs and, with{' '}
            <code>--from-tests</code>, every call the project’s own tests make. Whatever the original returned or threw is
            the answer the Rust has to give.
          </p>

          <h2 id="ports">Port by port</h2>
          <div className="not-prose -mx-1 overflow-x-auto">
            <table className="verify-table">
              <thead>
                <tr>
                  <th scope="col">Port</th>
                  <th scope="col">Recorded from the original</th>
                  <th scope="col">Replayed against the Rust</th>
                  <th scope="col">One thing it had to match</th>
                </tr>
              </thead>
              <tbody>
                {PORTS.map((p) => (
                  <tr key={p.name}>
                    <th scope="row">
                      <a href={p.href}>{p.name}</a>
                      <span>{p.what}</span>
                    </th>
                    <td data-label="Recorded from the original">{p.recorded}</td>
                    <td data-label="Replayed against the Rust" className="result">
                      {p.result}
                    </td>
                    <td data-label="One thing it had to match">{p.matched}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p>
            Each name links to the full write-up: every step, the speed with the slow cases included, and what was found and
            fixed in Rust Anything along the way.
          </p>

          <h2 id="gate">What gate refuses</h2>
          <p>
            Matching cases is the main check, not the only one. These are the ways a port could look done without being done,
            and the gate check that stops each. The full list is on the <a href="/docs/concepts/gate">gate page</a>.
          </p>
          <table>
            <thead>
              <tr>
                <th>A port that</th>
                <th>Is stopped by</th>
              </tr>
            </thead>
            <tbody>
              {REFUSED.map(([a, b]) => (
                <tr key={a}>
                  <td>{a}</td>
                  <td>{b}</td>
                </tr>
              ))}
            </tbody>
          </table>

          <h2 id="rerun">Run it again yourself</h2>
          <p>
            Every port keeps its crate, its inputs and, where the license allows, its recorded cases in{' '}
            <a href={`${REPO_URL}/tree/main/demo/real-world`}>demo/real-world</a>. Put the original in place as its README
            says, then:
          </p>
          <pre>
            <code>{`rust-anything record <crate> --inputs <crate>/inputs.jsonl
rust-anything diff <crate>
rust-anything gate <crate>`}</code>
          </pre>
          <p>
            <code>rust-anything selftest</code> checks the checker: it plants wrong ports and a tampered recording against a
            small built-in original, and requires <code>diff</code> or <code>gate</code> to refuse each one.
          </p>

          <h2 id="limits">What it can’t catch</h2>
          <p>
            A recording proves the port matches on the inputs it holds and on the fresh ones gate adds, not on every possible
            input. Behavior that depends on time, randomness, the machine or the network has to be pinned or left to the
            original. <a href="/docs/concepts/limits">What it can’t catch</a> lists the gaps, and each write-up says what
            its port leaves to the original.
          </p>
        </main>
      </div>
      <Footer locale={LOCALE} />
    </div>
  )
}
