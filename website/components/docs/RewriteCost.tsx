import { useEffect, useState, type PointerEvent } from 'react'
import { BILLS, DECADES, DOTS, across, money, quantile } from '../../lib/rewriteCost'
import { SITE_ORIGIN } from '../../lib/site'
import useCopy from '../useCopy'

const PATH = '/docs/migrate/ai-rewrite-cost'
const SIZES = [5000, 50000, 500000]
const MOST = 100000000
const TOP = 22
const STEP = 13
const FLOOR = TOP + (Math.max(...DOTS.map((dot) => dot.level)) + 1) * STEP

const clean = (text: string) => Math.min(MOST, Number(text.replace(/\D/g, '')))
const percent = (share: number) => `${100 * share}%`
const height = (level: number) => FLOOR - STEP * (level + 0.5)
const short = new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD', notation: 'compact', maximumSignificantDigits: 2, minimumSignificantDigits: 1 })

export default function RewriteCost() {
  const [lines, setLines] = useState(50000)
  const [near, setNear] = useState<number | null>(null)
  const { ready, copy, copied, failed } = useCopy(`${SITE_ORIGIN}${PATH}?lines=${lines}`)
  useEffect(() => {
    const given = clean(new URLSearchParams(location.search).get('lines') ?? '')
    if (given) setLines(given)
  }, [])

  const change = (next: number) => {
    setLines(next)
    history.replaceState(history.state, '', `${location.pathname}${next ? `?lines=${next}` : ''}${location.hash}`)
  }

  const point = (e: PointerEvent<SVGSVGElement>) => {
    const box = e.currentTarget.getBoundingClientRect()
    const away = DOTS.map((dot) => Math.hypot(dot.x * box.width - e.clientX + box.left, height(dot.level) - e.clientY + box.top))
    setNear(away.indexOf(Math.min(...away)))
  }

  const at = (share: number) => money(lines * quantile(share))
  const half = `${at(0.25)} to ${at(0.75)}`
  const dot = near === null ? null : DOTS[near]
  return (
    <section id="rewrite-cost" aria-label="Rewrite cost calculator" className="my-7 rounded-xl border border-line bg-card p-5 sm:p-7">
      <label htmlFor="rewrite-lines" className="font-medium">Lines of code you want to move</label>
      <input
        disabled={!ready}
        id="rewrite-lines"
        inputMode="numeric"
        autoComplete="off"
        value={lines ? lines.toLocaleString('en-US') : ''}
        onChange={(e) => change(clean(e.target.value))}
        className="mt-3 block w-full rounded-lg border border-line bg-bg px-3.5 py-2.5"
      />
      <div role="group" aria-label="Sizes to try" className="mt-3 flex flex-wrap gap-2 text-sm">
        {SIZES.map((size) => (
          <button key={size} type="button" disabled={!ready} aria-pressed={lines === size} onClick={() => change(size)} className="cursor-pointer rounded-md border border-line px-2.5 py-1.5 font-medium hover:bg-brand-soft aria-pressed:border-rust aria-pressed:text-rust">
            {size.toLocaleString('en-US')}
          </button>
        ))}
      </div>
      <div role="status" aria-atomic="true" className="mt-6 border-t border-line pt-6">
        <p className="!my-0 font-display text-3xl leading-tight font-semibold tracking-tight sm:text-4xl">About {at(0.5)}</p>
        <p className="!mt-3 !mb-0">
          That is the middle of {BILLS.length} published bills. Half of them come to {half}, the cheapest to {at(0)} and the most expensive to {at(1)}.
        </p>
      </div>
      <svg
        role="img"
        aria-label={`${BILLS.length} dots from ${at(0)} to ${at(1)}. Half of them lie between ${half}.`}
        width="100%"
        height={FLOOR + 24}
        className="mt-6 block overflow-visible text-xs"
        onPointerMove={point}
        onPointerDown={point}
        onPointerLeave={(e) => e.pointerType === 'mouse' && setNear(null)}
      >
        <rect x={percent(across(quantile(0.25)))} width={percent(across(quantile(0.75)) - across(quantile(0.25)))} y={TOP} height={FLOOR - TOP} rx="4" className="fill-rust/10" />
        <text x={percent(across(quantile(0.5)))} y="12" textAnchor="middle" className="fill-muted">half of them</text>
        <line x1="0" x2="100%" y1={FLOOR} y2={FLOOR} className="stroke-line" />
        {DECADES.map((step, i) => (
          <text key={step} x={percent(across(step))} y={FLOOR + 19} textAnchor={i ? (i < DECADES.length - 1 ? 'middle' : 'end') : 'start'} className="fill-muted">
            {short.format(step * lines)}
          </text>
        ))}
        {DOTS.map((one, i) => (
          <circle key={one.name} cx={percent(one.x)} cy={height(one.level)} r={i === near ? 7 : 5.5} strokeWidth="1.5" className={`stroke-card ${one.live ? 'fill-rust' : 'fill-muted'}`} />
        ))}
      </svg>
      <p aria-hidden="true" className="!mt-3 !mb-0 min-h-10 text-sm leading-5">
        {dot ? `${dot.name}: ${money((lines * dot.dollars) / dot.lines)} at your size. The real bill was ${money(dot.dollars)} for ${dot.lines.toLocaleString('en-US')} lines.` : 'Each dot is one rewrite. Tap or point at one to see its name.'}
      </p>
      <p aria-hidden="true" className="!mt-2 !mb-0 flex flex-wrap gap-x-5 gap-y-1 text-sm text-muted">
        <span className="flex items-center gap-2"><span className="size-2.5 rounded-full bg-rust" /> In use today</span>
        <span className="flex items-center gap-2"><span className="size-2.5 rounded-full bg-muted" /> All others</span>
      </p>
      <p className="!mt-6 !mb-0 text-sm leading-relaxed text-muted">
        These are other people&rsquo;s bills at your size. They are no quote for your code, and your own hours come on top.
      </p>
      <button type="button" disabled={!ready} onClick={copy} aria-live="polite" className="mt-4 cursor-pointer rounded-md border border-line px-3 py-2 text-sm font-semibold hover:bg-brand-soft">
        {copied ? 'Link copied' : failed ? 'Copy the address of this page instead' : 'Copy link to this result'}
      </button>
    </section>
  )
}
