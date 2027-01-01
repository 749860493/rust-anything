import { LIBRARIES, PRO } from '../../lib/pro'

export default function ProCard() {
  return (
    <a
      id="pro-card"
      href="/pro#lookup"
      className="group my-6 grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1.5 rounded-xl border border-rust/40 bg-brand-soft px-4 py-3.5 !text-fg !no-underline transition-colors hover:border-rust sm:gap-x-5 sm:px-5"
    >
      <strong className="text-[15px] leading-snug font-semibold sm:text-base">Using pandas, axios or Laravel?</strong>
      <span className="rounded-md bg-rust px-3 py-1.5 text-sm font-semibold text-white group-hover:underline sm:row-span-2 sm:py-2 dark:text-black">See Pro</span>
      <span className="col-span-2 text-sm leading-relaxed text-pretty text-muted sm:col-span-1">
        Pro knows what to use in Rust for {LIBRARIES} libraries and built-ins, and how each one differs. ${PRO.days90} once for 90 days.
      </span>
    </a>
  )
}
