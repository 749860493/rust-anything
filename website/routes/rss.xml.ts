import { defineHandler } from 'void'
import { BLOG, posts } from '../lib/blog.ts'
import { SITE_ORIGIN } from '../lib/site.ts'

const xml = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

export const GET = defineHandler((c) => {
  const items = posts.map(
    (post) => `  <item>
    <title>${xml(post.title)}</title>
    <link>${SITE_ORIGIN}${post.path}</link>
    <guid>${SITE_ORIGIN}${post.path}</guid>
    <pubDate>${new Date(post.date).toUTCString()}</pubDate>
    <description>${xml(post.description)}</description>
  </item>`,
  )
  const body = `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom">
<channel>
  <title>Rust Anything blog</title>
  <link>${SITE_ORIGIN}${BLOG.path}</link>
  <description>${xml(BLOG.description)}</description>
  <language>en</language>
  <atom:link href="${SITE_ORIGIN}/rss.xml" rel="self" type="application/rss+xml" />
${items.join('\n')}
</channel>
</rss>
`
  return c.body(body, 200, { 'Content-Type': 'application/rss+xml; charset=utf-8' })
})
