import { expect, test } from '@playwright/test'
import { LOCALES } from '../lib/locales'
import { docPages } from '../scripts/pages.mjs'

test('all published pages, translations and search results resolve', async ({ page }) => {
  test.setTimeout(150_000)
  const routes = ['/', '/about', '/brand', '/verify', '/pro', '/pro/setup']
  for (const { code } of LOCALES) {
    if (code !== 'en') routes.push('/' + code)
    routes.push(...docPages(code).map((entry: { route: string }) => entry.route))
  }

  await page.route('**/*', (route) => {
    const source = new URL(route.request().url())
    return source.hostname === '127.0.0.1' ? route.continue() : route.abort()
  })
  await page.goto('/robots.txt')
  const errors = await page.evaluate(
    async ({ paths, locales }) => {
      const origin = 'https://rustanything.ai'
      const issues: string[] = []
      const ids = new Map<string, Set<string>>()
      const fragments: [string, string, string][] = []
      const expected = new Set(paths)
      const parser = new DOMParser()
      const sitemap = parser.parseFromString(await (await fetch('/sitemap.xml')).text(), 'application/xml')
      const indexed = new Set([...sitemap.querySelectorAll('loc')].map((node) => new URL(node.textContent!).pathname))
      let next = 0
      async function worker() {
        while (next < paths.length) {
          const path = paths[next++]
          const response = await fetch(path)
          const html = parser.parseFromString(await response.text(), 'text/html')
          if (!response.ok || !html.title || html.querySelectorAll('main h1').length !== 1)
            issues.push(`Invalid page ${path}`)
          if (html.querySelector('link[rel=canonical]')?.getAttribute('href') !== origin + path)
            issues.push(`Canonical ${path}`)
          if (indexed.has(path) === !!html.querySelector('meta[name=robots][content*=noindex]'))
            issues.push(`Sitemap ${path}`)
          ids.set(path, new Set([...html.querySelectorAll('[id]')].map((el) => el.id)))
          for (const a of html.querySelectorAll('a[href], link[hreflang]')) {
            const url = new URL(a.getAttribute('href')!, origin + path)
            if (url.origin !== origin) continue
            const target = url.pathname
            if (url.hash) fragments.push([path, target, url.hash.slice(1)])
            if (
              !expected.has(target) &&
              (target.startsWith('/docs/') || /^\/[a-z]{2}(-[a-z]{2})?\//.test(target) || a.hasAttribute('hreflang'))
            ) {
              issues.push(`${path} links to missing ${target}`)
            }
          }
        }
      }
      await Promise.all(Array.from({ length: 4 }, worker))
      for (const locale of locales) {
        const index = (await (await fetch(`/search-index.${locale}.json`)).json()) as {
          href: string
          headings: { slug: string }[]
        }[]
        for (const entry of index) {
          if (!expected.has(entry.href)) issues.push(`Unknown search result ${entry.href}`)
          for (const heading of entry.headings) fragments.push([locale, entry.href, heading.slug])
        }
      }
      for (const [source, target, slug] of fragments) {
        const anchors = ids.get(target)
        if (!anchors?.has(slug) && !anchors?.has(decodeURIComponent(slug))) {
          issues.push(`${source} links to missing ${target}#${slug}`)
        }
      }
      return issues
    },
    { paths: routes, locales: LOCALES.map((l) => l.code) },
  )
  expect(errors).toEqual([])
})
