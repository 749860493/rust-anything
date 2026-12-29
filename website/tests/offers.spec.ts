import { expect, test } from '@playwright/test'
import { OFFER_PAGES } from '../lib/offers'
import { PROJECTS, SPONSORS_URL } from '../lib/sponsor'

test.beforeEach(async ({ page, baseURL }) => {
  await page.route('**/*', (route) =>
    new URL(route.request().url()).origin === baseURL ? route.continue() : route.abort(),
  )
})

for (const { path, label, title, description } of OFFER_PAGES) {
  test(`${path} has its own title, share picture and footer link`, async ({ page, request }) => {
    await page.goto(path)
    await expect(page).toHaveTitle(`${title} · Rust Anything`)
    expect(description.length).toBeLessThanOrEqual(160)
    await expect(page.locator('meta[name=description]')).toHaveAttribute('content', description)
    await expect(page.locator('meta[property="og:image"]')).toHaveAttribute('content', `https://rustanything.ai/og${path}.png`)
    const picture = await request.get(`/og${path}.png`)
    expect(picture.headers()['content-type']).toBe('image/png')
    expect(await (await request.get('/llms.txt')).text()).toContain(`(https://rustanything.ai${path})`)
    for (const from of ['/', '/tr', '/pro']) {
      await page.goto(from)
      const link = page.locator('footer').getByRole('link', { name: label, exact: true })
      await expect(link).toHaveAttribute('href', path)
      await expect(link).toHaveAttribute('lang', 'en')
    }
  })

  for (const width of [320, 390, 768, 1440]) {
    test(`${path} fits ${width}px without script errors`, async ({ page }) => {
      const errors: string[] = []
      page.on('pageerror', (error) => errors.push(String(error)))
      await page.setViewportSize({ width, height: 850 })
      await page.goto(path)
      await expect(page.locator('[data-island="components/site/Navbar"][data-hydrated]')).toBeVisible()
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width)
      expect(errors).toEqual([])
    })
  }
}

test('the sponsor page shows one main place, the others in one row and how the numbers were counted', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 })
  await page.goto('/sponsor')
  const main = page.getByRole('region', { name: 'Your logo first' })
  await expect(main).toContainText('$200')
  const next = (await page.getByRole('region', { name: 'Your logo next to the others' }).boundingBox())!
  const top = (await page.getByRole('region', { name: 'Your logo at the top of Rust Anything' }).boundingBox())!
  const box = (await main.boundingBox())!
  expect(next.y).toBe(top.y)
  expect(next.y).toBeGreaterThan(box.y + box.height)
  await expect(page.locator('main')).not.toContainText(/clicks (?!on a logo are not measured yet)/i)
  await expect(page.getByRole('region', { name: 'How we counted' })).toContainText('14 days up to 29 December 2026')
  for (const { name, visitors, downloads } of PROJECTS) {
    await expect(page.getByRole('row', { name })).toContainText(visitors.toLocaleString('en-US'))
    await expect(page.getByRole('row', { name })).toContainText(downloads.toLocaleString('en-US'))
    if (visitors > 1000) await expect(page.locator('dl > div').filter({ hasText: name })).toContainText(visitors.toLocaleString('en-US'))
  }
  const links = page.locator('main a[href^="https://github.com/sponsors/"]')
  await expect(links).toHaveCount(3)
  for (const link of await links.all()) {
    await expect(link).toHaveAttribute('href', SPONSORS_URL)
    await expect(link).toHaveAttribute('target', '_blank')
  }
})
