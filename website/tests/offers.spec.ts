import { expect, test, type Page } from '@playwright/test'
import { COMPANY, COMPANY_QUESTIONS } from '../lib/companies'
import { PRO_PAGES } from '../lib/locales'
import { OFFER_PAGES } from '../lib/offers'
import { COMPANY_CHECKOUT, COMPANY_PACK } from '../lib/pro'
import { PROJECTS, SPONSORS_URL } from '../lib/sponsor'

const graph = async (page: Page) =>
  (await page.locator('script[type="application/ld+json"]').allTextContents()).flatMap((text) => JSON.parse(text)['@graph'] ?? [])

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

test('the company page shows the price twice, each time with the one button that works today', async ({ page }) => {
  await page.goto('/companies')
  const cards = page.getByRole('region', { name: COMPANY.card.name })
  await expect(cards).toHaveCount(2)
  for (const card of await cards.all()) {
    await expect(card).toContainText(`$${COMPANY_PACK} once`)
    const button = card.getByRole('link').first()
    if (COMPANY_CHECKOUT) {
      await expect(button).toHaveAccessibleName(`Get the company pack for $${COMPANY_PACK} (opens in a new tab)`)
      await expect(button).toHaveAttribute('href', COMPANY_CHECKOUT)
      await expect(button).toHaveAttribute('target', '_blank')
      await expect(card).toContainText('Enter your VAT number at checkout')
      await expect(card).not.toContainText('Not on sale yet')
    } else {
      await expect(button).toHaveAccessibleName('Write to me')
      await expect(button).toHaveAttribute('href', 'mailto:hello@rustanything.ai?subject=Company%20pack')
      await expect(card).toContainText('Not on sale yet')
    }
  }
  const product = (await graph(page)).find((node) => node['@type'] === 'Product')
  expect(product?.offers.price).toBe(COMPANY_CHECKOUT ? COMPANY_PACK : undefined)
})

test('a click on the company checkout opens a new tab and sends only the page and the target', async ({ page, context, baseURL }) => {
  test.skip(!COMPANY_CHECKOUT, 'the company pack is not on sale yet')
  await context.route((url) => url.origin !== baseURL, (route) => route.abort())
  await page.goto('/companies')
  const sent = page.waitForRequest('**/api/event')
  const tab = context.waitForEvent('page')
  await page.getByRole('link', { name: /^Get the company pack/ }).first().click()
  expect((await sent).postDataJSON()).toEqual({ page: '/companies', to: 'checkout-company' })
  await (await tab).close()
})

test('the company page answers at most nine questions, by keyboard and in the structured data', async ({ page }) => {
  expect(COMPANY_QUESTIONS.length).toBeLessThanOrEqual(9)
  await page.goto('/companies')
  const questions = page.getByRole('region', { name: 'Questions' }).locator('details')
  await expect(questions).toHaveCount(COMPANY_QUESTIONS.length)
  for (const question of await questions.all()) {
    await expect(question.locator('p')).toBeHidden()
    await question.locator('summary').press('Enter')
    await expect(question.locator('p')).toBeVisible()
  }
  const faq = (await graph(page)).find((node) => node['@type'] === 'FAQPage')
  expect(faq.mainEntity.map(({ name }: { name: string }) => name)).toEqual(COMPANY_QUESTIONS.map(({ q }) => q))
  expect(JSON.stringify(faq)).not.toContain('](')
})

test('the company page has at most 720 words with every answer open', async ({ page }) => {
  await page.goto('/companies')
  await page.evaluate(() => document.querySelectorAll('details').forEach((details) => (details.open = true)))
  const words = (await page.locator('main').innerText()).split(/\s+/).filter((word) => /[\p{L}\p{N}]/u.test(word))
  expect(words.length).toBeLessThanOrEqual(720)
})

for (const [from, label] of [['/', 'For companies'], ['/docs/guides/after-the-port', 'For companies'], ['/tr', 'Şirketler için']] as const) {
  test(`${from} leads companies to the company pack from the top menu`, async ({ page }) => {
    await page.setViewportSize({ width: 1024, height: 800 })
    await page.goto(from)
    await expect(page.locator('header nav:visible').getByRole('link', { name: label })).toHaveAttribute('href', '/companies')
    const edge = await page.locator('header a:visible').last().evaluate((link) => innerWidth - link.getBoundingClientRect().right)
    expect(edge).toBeGreaterThanOrEqual(16)
    await page.setViewportSize({ width: 390, height: 800 })
    await page.locator('header button[aria-expanded]:visible').click()
    const link = page.getByRole('dialog').getByRole('link', { name: label })
    await link.click()
    await expect(page).toHaveURL(/\/companies$/)
  })
}

for (const path of PRO_PAGES) {
  test(`${path} leads companies to the company pack`, async ({ page }) => {
    await page.goto(path)
    const entry = page.locator('#pricing section[aria-labelledby="plan-company"]')
    await expect(entry).toContainText(`$${COMPANY_PACK}`)
    await expect(entry.getByRole('link')).toHaveAttribute('href', '/companies')
    await entry.getByRole('link').click()
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(/Move your program to Rust/)
  })
}
