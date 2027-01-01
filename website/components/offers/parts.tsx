import type { ReactNode } from 'react'
import Rich from '../Rich'
import { CloseIcon } from '../site/icons'
import { links, strong } from './styles'

export const count = (n: number) => n.toLocaleString('en-US')

export function Row({ columns, children }: { columns: string; children: ReactNode }) {
  return (
    <div className="overflow-hidden rounded-xl border border-line bg-line">
      <div className={`grid gap-px ${columns}`}>{children}</div>
    </div>
  )
}

export function Cell({ id, title, children }: { id: string; title: string; children: ReactNode }) {
  return (
    <section aria-labelledby={id} className="flex min-w-0 flex-col gap-4 bg-card p-5 sm:p-8">
      <h2 id={id} className="text-xl font-semibold">{title}</h2>
      {children}
    </section>
  )
}

export function Price({ usd, per, size = 'text-4xl' }: { usd: number; per: string; size?: string }) {
  return (
    <p className="text-sm text-muted">
      <span className={`font-display font-semibold tracking-tight tabular-nums text-fg ${size}`}>${count(usd)}</span>
      <span className="ms-1"> {per}</span>
    </p>
  )
}

export function Points({ items }: { items: string[] }) {
  return (
    <ul className={`divide-y divide-line border-y border-line text-[15px] leading-relaxed text-muted ${links} ${strong}`}>
      {items.map((item) => (
        <li key={item} className="py-3"><Rich text={item} /></li>
      ))}
    </ul>
  )
}

export function Story({ title, children, text }: { title: string; children: ReactNode; text: ReactNode }) {
  return (
    <div className="rounded-xl border border-line bg-card p-4 sm:p-5">
      <p className="text-sm font-semibold">{title}</p>
      {children}
      <p className={`text-sm leading-snug text-muted ${links}`}>{text}</p>
    </div>
  )
}

export function Figures({ items }: { items: string[][] }) {
  return (
    <dl className="my-3 grid grid-cols-2 gap-3 border-y border-line py-3 text-xs text-muted sm:gap-x-6 sm:text-sm">
      {items.map(([label, value]) => (
        <div key={label}>
          <dt>{label}</dt>{' '}
          <dd className="font-display text-lg font-semibold tabular-nums text-fg sm:text-2xl">{value}</dd>
        </div>
      ))}
    </dl>
  )
}

export function Questions({ items }: { items: { q: string; a: string }[] }) {
  return (
    <ul className="divide-y divide-line">
      {items.map(({ q, a }) => (
        <li key={q}>
          <details className="group">
            <summary className="flex cursor-pointer items-center justify-between gap-4 py-4 font-medium hover:text-rust">
              {q}
              <CloseIcon className="size-4 shrink-0 rotate-45 text-muted group-open:rotate-0" />
            </summary>
            <p className={`max-w-2xl pb-5 text-[15px] leading-relaxed text-muted ${links}`}><Rich text={a} /></p>
          </details>
        </li>
      ))}
    </ul>
  )
}
