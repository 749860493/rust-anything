import type { ReactNode } from 'react'
import Footer from '../site/Footer'
import { links } from './styles'

export default function OfferPage({
  navbar,
  title,
  intro,
  actions,
  aside,
  children,
}: {
  navbar: ReactNode
  title: ReactNode
  intro: ReactNode
  actions: ReactNode
  aside: ReactNode
  children: ReactNode
}) {
  return (
    <div className="min-h-screen bg-bg text-fg">
      <header className="sticky top-0 z-50 border-b border-line bg-bg/85 backdrop-blur-md">{navbar}</header>
      <div className="px-5 pt-7 pb-16 sm:px-8 sm:pt-12">
        <main id="main-content" className="mx-auto max-w-6xl text-pretty" tabIndex={-1}>
          <div className="mb-8 grid items-center gap-6 lg:mb-10 lg:grid-cols-[1.4fr_1fr] lg:gap-10">
            <div>
              <h1 className="font-display text-[clamp(1.875rem,3.4vw,3rem)] leading-[1.08] font-semibold tracking-tight text-balance">
                {title}
              </h1>
              <p className={`mt-3 max-w-xl leading-relaxed text-muted ${links}`}>{intro}</p>
              <div className="mt-4 flex flex-wrap items-center gap-x-5 gap-y-3 text-sm font-semibold">{actions}</div>
            </div>
            {aside}
          </div>
          {children}
        </main>
      </div>
      <Footer locale="en" />
    </div>
  )
}
