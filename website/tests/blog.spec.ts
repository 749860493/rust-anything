import { expect, test } from '@playwright/test'

const POST = '/blog/python-to-rust-port-still-wrong'

test('the blog lists its posts and each post opens from the menu', async ({ page }) => {
  await page.goto('/')
  await page.getByRole('navigation').getByRole('link', { name: 'Blog', exact: true }).first().click()
  await expect(page).toHaveURL('/blog')
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Blog')
  const post = page.getByRole('heading', { level: 2 }).getByRole('link').last()
  const title = await post.innerText()
  await post.click()
  await expect(page).toHaveURL(POST)
  await expect(page.getByRole('heading', { level: 1 })).toContainText(title)
  await expect(page.locator('time')).toHaveAttribute('datetime', /^\d{4}-\d{2}-\d{2}$/)
  await expect(page.getByRole('link', { name: 'Blog', exact: true }).first()).toHaveAttribute('href', '/blog')
})

test('a post has its own picture, date and author for search engines', async ({ page, request }) => {
  await page.goto(POST)
  const picture = await page.locator('meta[property="og:image"]').getAttribute('content')
  expect((await request.get(new URL(picture!).pathname)).headers()['content-type']).toBe('image/png')
  const data = JSON.parse((await page.locator('script[type="application/ld+json"]').textContent())!)['@graph'][0]
  expect(data).toMatchObject({
    '@type': 'BlogPosting',
    headline: await page.locator('meta[property="og:title"]').getAttribute('content'),
    image: picture,
    author: { name: 'Erkam Yaman' },
  })
  expect(data.dateModified >= data.datePublished).toBe(true)
})

test('posts are in the feed, the sitemap, llms.txt and the search', async ({ page, request }) => {
  const feed = await request.get('/rss.xml')
  expect(feed.headers()['content-type']).toContain('application/rss+xml')
  const text = await feed.text()
  expect(text).toContain(`<link>https://rustanything.ai${POST}</link>`)
  expect(text).not.toContain('Invalid Date')
  for (const file of ['/sitemap.xml', '/llms.txt']) expect(await (await request.get(file)).text()).toContain(POST)
  await page.goto('/blog')
  await page.getByRole('button', { name: /search/i }).click()
  await page.getByRole('dialog').getByRole('combobox').fill('port 43,911 checks')
  await expect(page.getByRole('option').first()).toContainText('43,911')
})

test('other languages lead to the English blog', async ({ request }) => {
  for (const path of ['/blog', POST]) {
    const response = await request.get(`/de${path}`, { maxRedirects: 0 })
    expect(response.status()).toBe(301)
    expect(response.headers().location).toBe(path)
    expect((await request.get(`${path}/`, { maxRedirects: 0 })).status()).toBe(301)
  }
})

test('the question in a post wraps instead of running off a phone', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 })
  await page.goto(POST)
  const block = page.locator('.language-text pre').first()
  expect(await block.evaluate((e) => e.scrollWidth <= e.clientWidth)).toBe(true)
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true)
})
