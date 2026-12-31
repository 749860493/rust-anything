import { expect, test } from '@playwright/test'

test('every rewritten program links to its source and the count in the title is right', async ({ page }) => {
  for (const path of ['/docs/migrate/rewritten-in-rust', '/zh/docs/migrate/rewritten-in-rust']) {
    await page.goto(path)
    const rows = page.locator('main table tbody tr')
    const count = await rows.count()
    expect(await page.title()).toContain(String(count))
    for (let i = 0; i < count; i++) {
      await expect(rows.nth(i).locator('td').first().getByRole('link')).toHaveAttribute('href', /^https:\/\/(?!rustanything)/)
    }
  }
})

test('the search field shortens the list and keeps the words in the address', async ({ page }) => {
  await page.goto('/docs/migrate/rewritten-in-rust')
  const rows = page.locator('#main-content table tbody tr')
  const all = await rows.count()
  const field = page.getByRole('searchbox', { name: 'Search the list' })
  const count = page.locator('#rewrite-search').getByRole('status')
  await expect(count).toHaveText(`${all} programs`)

  await field.fill('figma')
  await expect(count).toHaveText(`1 of ${all} programs`)
  await expect(page.getByRole('heading', { name: 'From JavaScript and TypeScript' })).toBeVisible()
  await expect(page.getByRole('heading', { name: 'From Go' })).toBeHidden()
  await expect(page).toHaveURL(/\?q=figma$/)

  await page.goto('/docs/migrate/rewritten-in-rust?q=discord%20go')
  await expect(rows.filter({ visible: true })).toHaveCount(2)
  await field.fill('')
  await expect(count).toHaveText(`${all} programs`)
  await expect(page).toHaveURL(/rewritten-in-rust$/)
})

test('the number beside each language is the number of its rows', async ({ page }) => {
  await page.goto('/docs/migrate/rewritten-in-rust')
  const links = page.locator('#main-content p a[href^="#from-"]')
  await expect(links).toHaveCount(7)
  const wrong = await links.evaluateAll((all) =>
    (all as HTMLAnchorElement[])
      .filter((link) => {
        const count = Number(link.nextSibling?.textContent?.match(/\((\d+)\)/)?.[1])
        let node = document.getElementById(link.hash.slice(1))?.nextElementSibling
        while (node && node.tagName !== 'TABLE') node = node.nextElementSibling
        return node?.querySelectorAll('tbody tr').length !== count
      })
      .map((link) => link.textContent),
  )
  expect(wrong).toEqual([])
})
