import { expect, test } from '@playwright/test'
import { check, EXAMPLES, guess, type Language, RULES } from '../lib/portcheck'
import { LIBRARIES } from '../lib/pro'

const PATH = '/docs/migrate/port-checker'

test('port checker marks the lines of a pasted function and shows both answers', async ({ page }) => {
  const sent: string[] = []
  page.on('request', (request) => sent.push(request.url() + (request.postData() ?? '')))
  await page.goto(PATH)
  const checker = page.locator('#port-checker')
  const status = checker.getByRole('status')
  await expect(status).toContainText('4 lines can answer differently in Rust.')

  const code = checker.getByRole('textbox', { name: 'Your code' })
  await expect(code).toBeEnabled()
  await code.dispatchEvent('paste')
  await code.fill('def secret_total(prices):\n    return round(sum(prices), 2)\n')
  await expect(checker.getByRole('combobox')).toHaveValue('python')
  await expect(status).toContainText('1 line can answer differently in Rust.')
  await expect(checker.getByRole('listitem')).toContainText(['Line 2'])
  await expect(checker).toContainText('round(2.5) gives 2')
  await expect(checker).toContainText('2.5_f64.round() gives 3')

  await code.blur()
  await expect.poll(() => sent.filter((text) => text.includes('/api/event')).map((text) => text.slice(text.indexOf('{')))).toEqual([JSON.stringify({ page: PATH, to: 'checker-used' })])

  await code.fill('x = 1')
  await expect(status).toContainText('That is no proof.')
  expect(sent.filter((text) => text.includes('secret_total'))).toEqual([])
})

test('port checker opens an example for the chosen language', async ({ page }) => {
  await page.goto(PATH)
  const checker = page.locator('#port-checker')
  await checker.getByRole('combobox').selectOption('go')
  await expect(checker.getByRole('textbox')).toHaveValue(EXAMPLES.go)
  await expect(checker.getByRole('status')).toContainText('3 lines can answer differently')
})

test('port checker shows a way to Pro above the tool', async ({ page }) => {
  for (const width of [320, 390, 1440]) {
    await page.setViewportSize({ width, height: 844 })
    await page.goto(PATH)
    const card = page.getByRole('link', { name: 'See Pro' })
    await expect(card).toContainText(`${LIBRARIES} libraries`)
    expect((await card.boundingBox())!.y).toBeLessThan((await page.locator('#port-checker').boundingBox())!.y)
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width)
  }
  await page.getByRole('link', { name: 'See Pro' }).click()
  await page.waitForURL('**/pro#lookup')
})

test('port checker recognizes its examples and leaves ordinary lines alone', () => {
  for (const [lang, code] of Object.entries(EXAMPLES)) {
    expect(guess(code), lang).toBe(lang)
    expect(check(code, lang as Language).length, lang).toBeGreaterThan(2)
  }
  for (const [lang, line] of [
    ['js', 'items.sort((a, b) => a - b)'], ['js', 'const url = "https://a.b/c"'], ['js', '// x.toFixed(2)'],
    ['python', 'x = "%s" % name'], ['python', 'def f(a: int, b: str) -> int:'], ['python', 'print("a / b")'], ['python', '"""\nround(x) % 2\n"""'], ['python', '_("%d days", days) % days'], ['python', 'if len(x) == 0:'], ['js', 'if (!a.length) return'], ['python', '# round(x)'],
    ['java', 'a.length;'], ['go', 'x := a[1:3]'], ['php', '$x = rtrim($y);'], ['ruby', 'x = {a: 1}'], ['csharp', 'int.MaxValue'],
  ] as [Language, string][]) expect(check(line, lang), line).toEqual([])
  expect(check('a = b % c\nx = 1\nd = e % f', 'python')).toMatchObject([{ lines: [{ line: 1 }, { line: 3 }], rules: [{ at: 'rounding-and-division' }] }])
  for (const rule of RULES.filter((r) => !/^(?:9223|1\.0 \/|-7|new\[\]|"[^"]*"\.match)/.test(r.old[0]))) {
    expect(check(rule.old[0], rule.lang).flatMap((found) => found.rules), rule.old[0]).toContain(rule)
  }
})
