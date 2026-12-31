import { useEffect, useMemo, useRef, useState } from 'react'
import { check, EXAMPLES, type Finding, guess, type Language, LANGUAGES, marked, SHORT } from '../../lib/portcheck'
import useCopy from '../useCopy'

const isExample = (code: string) => !code.trim() || Object.values(EXAMPLES).includes(code)
const places = (n: number) => `${n} ${n === 1 ? 'line' : 'lines'}`

const forAgent = (found: Finding[], name: string) =>
  [
    `When you port this code from ${name} to Rust, keep the original's answers on these lines. Written the obvious way, Rust answers differently there:`,
    '',
    ...found.flatMap(({ lines, rules }) => [
      ...lines.map(({ line, code }) => `- Line ${line}: \`${code}\``),
      ...rules.map(({ old, rust, why }) => `  - \`${old[0]}\` gives ${old[1]} in ${name}, \`${rust[0]}\` ${rust[1].startsWith('stops') ? '' : 'gives '}${rust[1]} in Rust. ${why}`),
    ]),
    '',
    'Record what the original answers before you write any Rust, then compare the port with it: https://rustanything.ai/docs/introduction/quick-start',
  ].join('\n')

export default function PortChecker() {
  const [ready, setReady] = useState(false)
  const [lang, setLang] = useState<Language>('js')
  const [code, setCode] = useState(EXAMPLES.js)
  const pasted = useRef(false)
  useEffect(() => setReady(true), [])

  const name = SHORT[lang]
  const found = useMemo(() => check(code, lang), [code, lang])
  const { copy, copied, failed } = useCopy(forAgent(found, name))

  const choose = (next: Language) => {
    setLang(next)
    if (isExample(code)) setCode(EXAMPLES[next])
  }
  const edit = (next: string) => {
    if (pasted.current || isExample(code)) setLang(guess(next) ?? lang)
    pasted.current = false
    setCode(next)
  }

  return (
    <section id="port-checker" aria-label="Port checker" className="my-7 rounded-xl border border-line bg-card p-5 sm:p-7">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <label htmlFor="port-code" className="font-medium">
          Your code
        </label>
        <span className="flex items-center gap-2 text-sm">
          <label htmlFor="port-lang" className="text-muted">
            Language
          </label>
          <select disabled={!ready} id="port-lang" value={lang} onChange={(e) => choose(e.target.value as Language)} className="cursor-pointer rounded-md border border-line bg-card px-2.5 py-1.5 font-medium">
            {Object.entries(LANGUAGES).map(([key, label]) => (
              <option key={key} value={key}>
                {label}
              </option>
            ))}
          </select>
        </span>
      </div>
      <textarea
        disabled={!ready}
        id="port-code"
        value={code}
        onPaste={() => {
          pasted.current = true
        }}
        onChange={(e) => edit(e.target.value)}
        spellCheck={false}
        autoCapitalize="off"
        autoComplete="off"
        wrap="off"
        rows={Math.min(18, Math.max(7, code.split('\n').length + 1))}
        className="mt-3 block w-full resize-y rounded-lg border border-line bg-bg p-3.5 font-mono text-[13px] leading-relaxed"
      />
      <div role="status" aria-atomic="true" className="mt-6 border-t border-line pt-6">
        <p className="!my-0 font-display text-2xl leading-tight font-semibold tracking-tight sm:text-3xl">
          {found.length ? `${places(marked(found))} can answer differently in Rust.` : code.trim() ? 'Nothing from our list in here.' : 'Paste a function to check it.'}
        </p>
        {!found.length && code.trim() && (
          <p className="!mt-3 !mb-0">That is no proof. Time zones, dates and your own rules are not on the list, so compare real answers before you switch.</p>
        )}
      </div>
      {found.length > 0 && (
        <>
          <ul className="!my-0 !list-none !ps-0">
            {found.map(({ lines, rules }) => (
              <li key={rules[0].old[0]} className="!mt-6">
                <div className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 text-sm">
                  {lines.slice(0, 3).map(({ line, code: text }) => (
                    <p key={line} className="!my-0 contents">
                      <span className="text-muted">Line {line}</span>
                      <span className="truncate font-mono text-[13px] font-semibold" title={text}>
                        {text}
                      </span>
                    </p>
                  ))}
                </div>
                {lines.length > 3 && (
                  <p className="!my-0 text-sm text-muted">
                    {lines.length === 4 ? 'and line' : `and ${lines.length - 3} more: lines`} {lines.slice(3, 23).map(({ line }) => line).join(', ')}
                    {lines.length > 23 && ' …'}
                  </p>
                )}
                {rules.map(({ old, rust, why, at }) => (
                  <div key={old[0]} className="mt-3 border-s-2 border-line ps-4">
                    <dl className="!my-0 grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1 text-sm">
                      {([[name, old, 'text-fg'], ['Rust', rust, 'text-bad']] as const).map(([who, [run, answer], tone]) => (
                        <div key={who} className="contents">
                          <dt className="!my-0 text-muted">{who}</dt>
                          <dd className="!my-0 min-w-0">
                            <span className="font-mono text-[13px] break-words">{run}</span> {!answer.startsWith('stops') && <span className="text-muted">gives </span>}
                            <strong className={`font-mono text-[13px] break-words ${tone}`}>{answer}</strong>
                          </dd>
                        </div>
                      ))}
                    </dl>
                    <p className="!mt-1.5 !mb-0 text-sm leading-relaxed text-muted">
                      {why} <a href={`/docs/migrate/what-breaks#${at}`}>More like this</a>
                    </p>
                  </div>
                ))}
              </li>
            ))}
          </ul>
          <button type="button" disabled={!ready} onClick={copy} aria-live="polite" className="mt-7 cursor-pointer rounded-md border border-line px-3 py-2 text-sm font-semibold hover:bg-brand-soft">
            {copied ? 'Copied' : failed ? 'Copying is blocked here' : 'Copy this list for your agent'}
          </button>
        </>
      )}
    </section>
  )
}
