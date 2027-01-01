export type Bill = { name: string; lines: number; dollars: number; live?: boolean }

export const BILLS: Bill[] = [
  { name: 'Bun', lines: 535496, dollars: 165000, live: true },
  { name: 'GitHub Copilot’s runtime', lines: 430000, dollars: 120000, live: true },
  { name: 'App for more than 60 countries', lines: 716215, dollars: 70000, live: true },
  { name: 'A copy of curl', lines: 200000, dollars: 8600 },
  { name: 'Six small language interpreters', lines: 71029, dollars: 5837.49 },
  { name: 'eZeus, a city-building game', lines: 155000, dollars: 5747 },
  { name: 'NICAM, a climate model', lines: 140000, dollars: 5589 },
  { name: 'freediag, a car diagnosis tool', lines: 30000, dollars: 2771 },
  { name: 'Zopfli, a compressor, in 2024', lines: 3000, dollars: 2500 },
  { name: 'cBioPortal’s backend', lines: 130000, dollars: 2000 },
  { name: '57 small BSD tools', lines: 27268, dollars: 1634 },
  { name: 'Diat, a phone app', lines: 247000, dollars: 1300 },
  { name: 'Compiler of the Gleam language', lines: 135313, dollars: 1267 },
  { name: 'pdfTeX', lines: 43231, dollars: 1238 },
  { name: 'Software of a clothing maker', lines: 603000, dollars: 1101.95 },
  { name: 'Endless Expedition, a game server', lines: 20478, dollars: 700, live: true },
  { name: '21 small C programs', lines: 20670, dollars: 695.38 },
  { name: 'Pi, a coding agent', lines: 188000, dollars: 673 },
  { name: 'Pele, a diagram library', lines: 53264, dollars: 629 },
  { name: 'App with legal information', lines: 19200, dollars: 528 },
  { name: 'Seven open source libraries', lines: 71362, dollars: 506.04 },
  { name: 'Web version of tapStory, a beta', lines: 80000, dollars: 425 },
  { name: 'rune, a text editor', lines: 65000, dollars: 400, live: true },
  { name: 'Vinylogue, a music app', lines: 6466, dollars: 353, live: true },
  { name: 'Pi Dash’s backend', lines: 101000, dollars: 350, live: true },
  { name: 'Parts of 12 C projects', lines: 28000, dollars: 173.73 },
  { name: 'Pilot Episode, a game', lines: 20000, dollars: 150 },
  { name: 'Python part of MLX, in 2024', lines: 15000, dollars: 70 },
  { name: '12 parts of shopping mall software', lines: 35970, dollars: 50.29 },
  { name: 'Zopfli again, in 2025', lines: 4774, dollars: 50 },
  { name: 'JustHTML, an HTML parser', lines: 7611, dollars: 29.41 },
  { name: 'Production planning of a furniture maker', lines: 15100, dollars: 25.58 },
  { name: 'Medicare’s hospital payment calculator', lines: 41918, dollars: 12.69 },
  { name: 'bukio, a bookkeeping tool', lines: 37250, dollars: 12, live: true },
  { name: 'Eight small COBOL programs of a study', lines: 2878, dollars: 7.41 },
  { name: 'Three COBOL demo programs', lines: 1500, dollars: 7.12 },
  { name: 'Doom, in one pass', lines: 42000, dollars: 5.31 },
  { name: 'cJSON, a small library', lines: 3200, dollars: 3 },
]

const perLine = BILLS.map((bill) => bill.dollars / bill.lines).sort((a, b) => a - b)

export const quantile = (share: number) => {
  const at = share * (perLine.length - 1)
  const low = perLine[Math.floor(at)]
  return low + (perLine[Math.ceil(at)] - low) * (at % 1)
}

export const money = (dollars: number) => {
  const rounded = Number(dollars.toPrecision(2))
  return `$${rounded.toLocaleString('en-US', { minimumFractionDigits: rounded % 1 ? 2 : 0 })}`
}

export const DECADES = [0.0001, 0.001, 0.01, 0.1, 1]

export const across = (dollarsPerLine: number) => (Math.log10(dollarsPerLine) + 4) / 4

const TOUCHING = 0.042

export const DOTS = [...BILLS]
  .sort((a, b) => a.dollars / a.lines - b.dollars / b.lines)
  .reduce<(Bill & { x: number; level: number })[]>((placed, bill) => {
    const x = across(bill.dollars / bill.lines)
    let level = 0
    while (placed.some((dot) => dot.level === level && x - dot.x < TOUCHING)) level++
    return [...placed, { ...bill, x, level }]
  }, [])
