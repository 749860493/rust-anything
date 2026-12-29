import Navbar from '../../components/site/Navbar' with { island: 'load' }
import Footer from '../../components/site/Footer'
import { BLOG, longDate, posts } from '../../lib/blog'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'

const LOCALE = 'en'

export default function Blog() {
  return (
    <div className="min-h-screen bg-bg text-fg">
      <header className="sticky top-0 z-50 border-b border-line bg-bg/85 backdrop-blur-md">
        <Navbar currentPath={BLOG.path} locale={LOCALE} ui={messages(LOCALE).ui} nav={localizedNav(LOCALE)} />
      </header>
      <main id="main-content" className="mx-auto max-w-5xl px-5 pt-12 pb-20 sm:px-8 sm:pt-16" tabIndex={-1}>
        <h1 className="font-display text-4xl font-semibold tracking-tight sm:text-5xl">{BLOG.title}</h1>
        <p className="mt-4 max-w-xl text-lg leading-relaxed text-muted">
          {BLOG.description}{' '}
          <a href="/rss.xml" className="text-fg underline underline-offset-4 hover:text-rust">
            Follow by RSS
          </a>
        </p>
        <ul className="mt-12 border-t border-line">
          {posts.map((post) => (
            <li
              key={post.path}
              className="grid items-start gap-x-10 gap-y-5 border-b border-line py-10 sm:grid-cols-[minmax(0,1fr)_16rem] lg:grid-cols-[minmax(0,1fr)_22rem]"
            >
              <div>
                <h2 className="font-display text-2xl leading-tight font-semibold tracking-tight text-balance sm:text-3xl">
                  <a href={post.path} className="hover:underline hover:decoration-1 hover:underline-offset-4">
                    {post.title}
                  </a>
                </h2>
                <time dateTime={post.date} className="mt-3 block text-sm text-muted">
                  {longDate(post.date)}
                </time>
                <p className="mt-3 max-w-xl leading-relaxed text-muted">{post.description}</p>
              </div>
              <a href={post.path} tabIndex={-1} aria-hidden className="max-sm:-order-1">
                <img
                  src={post.image}
                  alt=""
                  width={1600}
                  height={900}
                  className="h-auto w-full rounded-lg border border-line"
                />
              </a>
            </li>
          ))}
        </ul>
      </main>
      <Footer locale={LOCALE} />
    </div>
  )
}
