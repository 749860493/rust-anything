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
