import { useEffect, useState } from 'react'
import { CALCULATOR, STEPS, times, wholeRun } from '../../lib/speedup'
import { fill, withLocale } from '../../lib/locales'
import { SITE_ORIGIN } from '../../lib/site'
import Rich from '../Rich'
import useCopy from '../useCopy'

const PATH = '/docs/migrate/speedup-calculator'

const nearest = (speed: number) =>
  STEPS.reduce((best, step, i) => (Math.abs(Math.log(step / speed)) < Math.abs(Math.log(STEPS[best] / speed)) ? i : best), 0)

function Bar({ label, part, rest, longest }: { label: string; part: number; rest: number; longest: number }) {
  return (
    <div className="flex items-center gap-3 text-sm text-muted">
      <span className="w-16 shrink-0">{label}</span>
      <span className="flex h-6 flex-1 gap-0.5">
        <span className="rounded-s-sm bg-rust" style={{ width: `${(part / longest) * 100}%` }} />
        <span className="rounded-e-sm bg-muted/40" style={{ width: `${(rest / longest) * 100}%` }} />
      </span>
    </div>
  )
}

export default function SpeedupCalculator({ locale = 'en' }: { locale?: string }) {
  const t = locale === 'zh' ? CALCULATOR.zh : CALCULATOR.en
  const [ready, setReady] = useState(false)
  const [share, setShare] = useState(62)
  const [speed, setSpeed] = useState(3)
  useEffect(() => {
    const query = new URLSearchParams(location.search)
    const given = Number(query.get('share'))
    const faster = Number(query.get('speed'))
    if (given >= 1 && given <= 100) setShare(Math.round(given))
    if (faster >= 0.1 && faster <= 1000) setSpeed(faster)
    setReady(true)
  }, [])

  const change = (nextShare: number, nextSpeed: number) => {
    setShare(nextShare)
    setSpeed(nextSpeed)
    history.replaceState(history.state, '', `?share=${nextShare}&speed=${nextSpeed}${location.hash}`)
  }

  const whole = wholeRun(share, speed)
  const rest = 100 - share
  const part = share / speed
  const longest = Math.max(100, part + rest)
  const values = {
    whole: times(whole),
    limit: times(100 / rest),
    after: String(Number((100 / whole).toFixed(1))),
    rest: String(rest),
  }
  const { copy, copied, failed } = useCopy(`${SITE_ORIGIN}${withLocale(PATH, locale)}?share=${share}&speed=${speed}`)
  return (
    <section id="speedup-calculator" aria-label={t.name} className="my-7 rounded-xl border border-line bg-card p-5 sm:p-7">
      <label htmlFor="part-share" className="flex justify-between gap-3 font-medium">
        {t.share} <span className="text-rust">{share}%</span>
      </label>
      <input disabled={!ready} type="range" id="part-share" min="1" max="100" value={share} aria-valuetext={`${share}%`} onChange={(e) => change(Number(e.target.value), speed)} className="h-9 w-full cursor-pointer accent-rust" />
      <label htmlFor="part-speed" className="mt-3 flex justify-between gap-3 font-medium">
        {t.speed} <span className="text-rust">{speed}×</span>
      </label>
      <input disabled={!ready} type="range" id="part-speed" min="0" max={STEPS.length - 1} value={nearest(speed)} aria-valuetext={`${speed}×`} onChange={(e) => change(share, STEPS[Number(e.target.value)])} className="h-9 w-full cursor-pointer accent-rust" />
      <div role="group" aria-label={t.measured} className="mt-1 flex flex-wrap items-center gap-2 text-sm">
        <span className="text-muted">{t.measured}</span>
        {t.ports.map(([name, value]) => (
          <button key={name} type="button" disabled={!ready} aria-pressed={speed === value} onClick={() => change(share, value as number)} className="cursor-pointer rounded-md border border-line px-2.5 py-1.5 font-medium hover:bg-brand-soft aria-pressed:border-rust aria-pressed:text-rust">
            {name} {value}×
          </button>
        ))}
      </div>
      <div className="mt-6 border-t border-line pt-6">
        <div role="status" aria-atomic="true">
          <p className="!my-0 font-display text-3xl leading-tight font-semibold tracking-tight sm:text-4xl">
            {fill(whole >= 1 ? t.result : t.slower, values)}
          </p>
          <p className="!mt-3 !mb-0">
            {fill(t.seconds, values)} {rest ? fill(t.limit, values) : t.noLimit}
          </p>
        </div>
        <div aria-hidden="true" className="mt-5 space-y-2">
          <Bar label={t.before} part={share} rest={rest} longest={longest} />
          <Bar label={t.after} part={part} rest={rest} longest={longest} />
          <p className="!mt-3 !mb-0 flex flex-wrap gap-x-5 text-sm text-muted">
            <span className="flex items-center gap-2"><span className="size-2.5 rounded-xs bg-rust" /> {t.partKey}</span>
            <span className="flex items-center gap-2"><span className="size-2.5 rounded-xs bg-muted/40" /> {t.restKey}</span>
          </p>
        </div>
        <p className="!mt-6 !mb-0 text-sm leading-relaxed text-muted">
          <Rich text={t.next} locale={locale} />
        </p>
        <button type="button" disabled={!ready} onClick={copy} aria-live="polite" className="mt-4 cursor-pointer rounded-md border border-line px-3 py-2 text-sm font-semibold hover:bg-brand-soft">
          {copied ? t.copied : failed ? t.failed : t.copy}
        </button>
      </div>
    </section>
  )
}
