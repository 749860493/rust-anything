import { expect, test } from '@playwright/test'

test('the title counts the projects, every number links to a fixed line in the source, and both languages use the same links', async ({ page }) => {
  const links: string[][] = []
  for (const path of ['/docs/real-world/by-others', '/zh/docs/real-world/by-others']) {
    await page.goto(path)
    const rows = page.locator('main table tbody tr')
    expect(await page.title()).toMatch(new RegExp(`(^|\\D)${await rows.count()}(\\D|$)`))
    const sources = await rows.locator('td:nth-child(2) a').evaluateAll((all) => all.map((a) => (a as HTMLAnchorElement).href))
    for (const href of sources) expect(href).toMatch(/^https:\/\/github\.com\/[^/]+\/[^/]+\/blob\/[0-9a-f]{40,64}\/[^#]+(#L\d+)?$/)
    links.push(sources)
  }
  expect(links[0].length).toBeGreaterThan(20)
  expect(links[0].slice().sort()).toEqual(links[1].slice().sort())
})
