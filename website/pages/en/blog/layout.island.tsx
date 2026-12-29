import { useShared } from '@void/react'
import Navbar from '../../../components/site/Navbar' with { island: 'load' }
import Toc from '../../../components/docs/Toc' with { island: 'load' }
import ProNote from '../../../components/docs/ProNote'
import Footer from '../../../components/site/Footer'
import { BLOG, longDate, postAt } from '../../../lib/blog'
import { messages } from '../../../lib/i18n'
import { localizedNav } from '../../../lib/nav'

const LOCALE = 'en'

export default function PostLayout({ children }: { children: React.ReactNode }) {
  const path = useShared<{ path?: string }>()?.path ?? ''
  const post = postAt(path)
  const { ui } = messages(LOCALE)

  return (
    <div className="min-h-screen bg-bg text-fg">
      <header className="sticky top-0 z-50 border-b border-line bg-bg/85 backdrop-blur-md">
        <Navbar currentPath={path} locale={LOCALE} ui={ui} nav={localizedNav(LOCALE)} />
      </header>
      <div className="mx-auto flex w-full max-w-[1440px]">
        <div className="hidden w-64 shrink-0 xl:block" />
        <div className="min-w-0 flex-1 px-5 pt-8 pb-16 sm:px-8 lg:px-12">
          <div className="mx-auto max-w-3xl">
            <div className="mb-6 flex flex-wrap items-center justify-between gap-x-6 gap-y-2 text-sm text-muted">
              <a href={BLOG.path} className="hover:text-fg">
                <span aria-hidden>‹ </span>
                {BLOG.title}
              </a>
              {post && (
                <p>
                  <a href="/about" className="hover:text-fg">
                    Erkam Yaman
                  </a>
                  , <time dateTime={post.date}>{longDate(post.date)}</time>
                </p>
              )}
            </div>
            <main id="main-content" className="void-md post" tabIndex={-1}>
              {children}
            </main>
            <ProNote currentPath={path} />
          </div>
        </div>
        <aside aria-label={ui.onThisPage} className="hidden w-64 shrink-0 xl:block">
          <Toc variant="rail" ui={ui} />
        </aside>
      </div>
      <Footer locale={LOCALE} />
    </div>
  )
}
