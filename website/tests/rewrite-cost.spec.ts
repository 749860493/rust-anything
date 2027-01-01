import { expect, test } from '@playwright/test'
import { BILLS, quantile } from '../lib/rewriteCost'

const PAGE = '/docs/migrate/ai-rewrite-cost'

test('the calculator shows the middle bill at the given size and keeps the size in the address', async ({ page }) => {
  await page.goto(PAGE)
  const calculator = page.locator('#rewrite-cost')
  const result = calculator.getByRole('status')
  await expect(result).toContainText('About $420')
  await expect(result).toContainText('Half of them come to $180 to $2,000, the cheapest to $6.30 and the most expensive to $42,000.')

  const field = calculator.getByRole('textbox', { name: 'Lines of code you want to move' })
  await expect(field).toBeEnabled()
  await field.fill('200000')
  await expect(field).toHaveValue('200,000')
  await expect(result).toContainText('About $1,700')
  await expect(page).toHaveURL(/\?lines=200000$/)

  await calculator.getByRole('button', { name: '5,000', exact: true }).click()
  await expect(result).toContainText('About $42')
  await field.fill('')
  await expect(result).toContainText('About $0')
  await expect(page).toHaveURL(/ai-rewrite-cost$/)
})

test('a shared size opens with its result', async ({ page }) => {
  for (const [size, text] of [['5000', 'About $42'], ['1,000,000', 'About $8,400'], ['abc', 'About $420']]) {
    await page.goto(`${PAGE}?lines=${size}`)
    await expect(page.locator('#rewrite-cost').getByRole('status')).toContainText(text)
  }
})

test('pointing at a dot names the project', async ({ page }) => {
  await page.goto(PAGE)
  const calculator = page.locator('#rewrite-cost')
  await expect(calculator.getByRole('textbox')).toBeEnabled()
  await expect(calculator.locator('circle')).toHaveCount(BILLS.length)
  await calculator.locator('circle').last().hover()
  await expect(calculator).toContainText('Zopfli, a compressor, in 2024: $42,000 at your size. The real bill was $2,500 for 3,000 lines.')
})

test('the table and the calculator hold the same bills and the title counts both tables', async ({ page }) => {
  await page.goto(PAGE)
  const tables = page.locator('main table')
  const rows = await tables.first().locator('tbody tr').evaluateAll((all) =>
    all.map((row) => [...row.querySelectorAll('td')].map((cell, i) => (i ? cell.textContent : cell.querySelector('a')?.textContent) ?? '')),
  )
  const number = (text: string) => Number(text.replace(/[$,]/g, ''))
  expect(rows.map(([name, lines, bill]) => [name, number(lines), Math.round(number(bill))])).toEqual(
    BILLS.map(({ name, lines, dollars }) => [name, lines, Math.round(dollars)]),
  )
  for (const [i, row] of rows.entries()) {
    const cents = (100 * BILLS[i].dollars) / BILLS[i].lines
    expect(Math.abs(number(row[3]) - cents) / cents, row[0]).toBeLessThan(0.05)
  }
  const more = await tables.last().locator('tbody tr').count()
  expect(await page.title()).toContain(`${rows.length + more} published bills`)
  expect(quantile(0.5)).toBeCloseTo(0.0084, 4)
})
