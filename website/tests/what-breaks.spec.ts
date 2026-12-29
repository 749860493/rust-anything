import { expect, test } from '@playwright/test'

test('the count of differences in the title is the number of rows, and both languages show the same answers', async ({ page }) => {
  const answers: string[][] = []
  for (const path of ['/docs/migrate/what-breaks', '/zh/docs/migrate/what-breaks']) {
    await page.goto(path)
    const rows = page.locator('main table tbody tr')
    expect(await page.title()).toContain(` ${await rows.count()} `)
    answers.push(await rows.locator('td code').allTextContents())
  }
  expect(answers[0].slice().sort()).toEqual(answers[1].slice().sort())
})
