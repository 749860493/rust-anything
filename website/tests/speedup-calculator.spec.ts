import { expect, test } from '@playwright/test'

test('speedup calculator works out the whole run and keeps the numbers in the address', async ({ page }) => {
  await page.goto('/docs/migrate/speedup-calculator')
  const calculator = page.locator('#speedup-calculator')
  const result = calculator.getByRole('status')
  await expect(result).toContainText('The whole run gets 1.70× faster.')
  await expect(result).toContainText('no port can get past 2.63×')
  const share = calculator.getByRole('slider', { name: /Time spent/ })
  await expect(share).toBeEnabled()

  const port = calculator.getByRole('button', { name: /vercel\/ms/ })
  await port.click()
  await expect(port).toHaveAttribute('aria-pressed', 'true')
  await expect(result).toContainText('The whole run gets slower: 0.67×.')

  await share.press('End')
  await expect(page).toHaveURL(/\?share=100&speed=0\.56$/)
  await expect(result).toContainText('Nothing else is left to slow it down.')
})

test('a shared speedup result opens with its numbers in both languages', async ({ page }) => {
  for (const [path, text] of [
    ['/docs/migrate/speedup-calculator?share=80&speed=5.3', '2.85× faster'],
    ['/zh/docs/migrate/speedup-calculator?share=80&speed=5.3', '2.85×'],
    ['/docs/migrate/speedup-calculator?share=900&speed=abc', '1.70× faster'],
  ]) {
    await page.goto(path)
    await expect(page.locator('#speedup-calculator').getByRole('status')).toContainText(text)
  }
})

test('the text for AI tools holds the pages without their component code', async ({ request }) => {
  const text = await (await request.get('/llms-full.txt')).text()
  expect(text).toContain('# Rust speedup calculator')
  expect(text).toContain('# Programs rewritten in Rust')
  expect(text).not.toMatch(/^<[A-Z]\w+ .*\/>$/m)
})
