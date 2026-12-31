import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const WALL = 'docs/assets/sponsors/wall'
const RAW = `https://raw.githubusercontent.com/erkamyaman/rust-anything/main/${WALL}`
const SPONSOR_PAGE = 'https://github.com/sponsors/erkamyaman'

const read = (path) => readFileSync(join(ROOT, path))
const png = (path) => `data:image/png;base64,${read(path).toString('base64')}`

const BROWSER302 = `<rect x="1.25" y="1.25" width="29.5" height="29.5" rx="8.25" fill="#0B0D11" stroke="#F8FAFC" stroke-opacity=".22" stroke-width="1.25"/><path d="M7.4 11.1l8.5-4.9 5.6 3.2-8.5 4.9-5.6-3.2Z" fill="#F8FAFC"/><path d="M7.4 11.1l5.6 3.2v9.6l-5.6-3.2v-9.6Z" fill="#94A3B8" fill-opacity=".82"/><path d="M15.3 15l9.3-5.4V20l-9.3 5.4V15Z" fill="#16C76A"/><path d="M17.7 16.4l4.6-2.7v4.9l-4.6 2.7v-4.9Z" fill="#0B0D11"/><circle cx="20" cy="17.5" r="1.4" fill="#16C76A"/>`

const vector = (viewBox, body) => ({ viewBox, body })
const svgFile = (path, colors = {}) => {
  let text = read(path).toString()
  for (const [from, to] of Object.entries(colors)) text = text.replaceAll(from, to)
  return vector(text.match(/viewBox="([^"]+)"/)[1], text.replace(/^[\s\S]*?<svg[^>]*>/, '').replace(/<\/svg>\s*$/, ''))
}
const neonMark = (theme) => svgFile(`docs/assets/sponsors/neon-logo-${theme}.svg`).body.match(/<path[^>]*>/)[0]

const COMPANIES = {
  coderabbit: { tier: 'platinum', name: 'CodeRabbit', link: 'https://coderabbit.link/er-kam', avatar: 'coderabbitai' },
  hydralabs: { tier: 'gold', name: 'HydraLabs', link: 'https://www.hydralabs.ai/pricing', image: () => png('website/public/brands/hydralabs.png') },
  neon: { tier: 'gold', name: 'Neon', link: 'https://neon.com', logo: (theme) => vector('-4 -4 52 52', neonMark(theme)) },
  browser302: { tier: 'gold', name: 'Browser302', link: 'https://browser302.com/?ref=erkamyaman', logo: () => vector('0 0 32 32', BROWSER302) },
  'context-mode': { tier: 'partner', name: 'Context Mode', link: 'https://contextmode.ai', logo: () => svgFile('website/public/brands/contextmode.svg') },
  'atak-domain': {
    tier: 'domain',
    name: 'Atak Domain',
    link: 'https://www.atakdomain.com/',
    logo: (theme) => svgFile('docs/assets/sponsors/atak-domain.svg', theme === 'dark' ? { '#352e76': '#ffffff', '#404040': '#e6e6e6' } : {}),
  },
}

const EXA = `<div align="center">

![Exa logo](https://exa.imgix.net/site/brand/exa-mark-email.png)

Sponsored by **Exa**, the search engine for AI. [Try Exa Search →](<https://exa.ai/?utm_source=github&utm_medium=readme&utm_campaign=oss_builder_grant&utm_content=oss_6d73649a4b7e721f497273e1d0dbd75c>)

</div>`

const PEOPLE = [
  ['santoshyadavdev', 'Santosh Yadav'],
  ['hakansoyturk', 'Hakan Soytürk'],
  ['aliyilmazco', 'Ali Yilmaz'],
  ['fatihuzuntas', 'Fatih Uzuntaş'],
  ['bugrcvi', 'bugrcvi'],
  ['AzazelDeathWorks', 'Azazel'],
  ['poyrazavsever', 'Poyraz Avsever'],
  ['stella-h-choi', 'HyunJI'],
]
const PAST = [
  ['ashley-hunter', 'Ashley Hunter'],
  ['trycortexai', 'starwish.ing'],
  ['omerrgoren', 'omerrgoren'],
]

const TITLES = {
  EN: ['Platinum Sponsor', 'Gold Sponsors', 'Partner', 'Domain Sponsor', 'Sponsors', 'Past Sponsors'],
  AR: ['الراعي البلاتيني', 'الرعاة الذهبيون', 'الشريك', 'راعي النطاق', 'الرعاة', 'رعاة سابقون'],
  AZ: ['Platin sponsor', 'Qızıl sponsorlar', 'Tərəfdaş', 'Domen sponsoru', 'Sponsorlar', 'Keçmiş sponsorlar'],
  DE: ['Platin-Sponsor', 'Gold-Sponsoren', 'Partner', 'Domain-Sponsor', 'Sponsoren', 'Frühere Sponsoren'],
  ES: ['Patrocinador platino', 'Patrocinadores oro', 'Colaborador', 'Patrocinador del dominio', 'Patrocinadores', 'Patrocinadores anteriores'],
  FA: ['حامی پلاتینی', 'حامیان طلایی', 'همکار', 'حامی دامنه', 'حامیان', 'حامیان پیشین'],
  FIL: ['Platinum sponsor', 'Mga gold sponsor', 'Partner', 'Domain sponsor', 'Mga sponsor', 'Mga dating sponsor'],
  FR: ['Sponsor platine', 'Sponsors or', 'Partenaire', 'Sponsor du nom de domaine', 'Sponsors', 'Anciens sponsors'],
  HI: ['प्लैटिनम प्रायोजक', 'गोल्ड प्रायोजक', 'पार्टनर', 'डोमेन प्रायोजक', 'प्रायोजक', 'पूर्व प्रायोजक'],
  ID: ['Sponsor platinum', 'Sponsor emas', 'Mitra', 'Sponsor domain', 'Sponsor', 'Sponsor sebelumnya'],
  IT: ['Sponsor platino', 'Sponsor oro', 'Partner', 'Sponsor del dominio', 'Sponsor', 'Ex sponsor'],
  JA: ['プラチナスポンサー', 'ゴールドスポンサー', 'パートナー', 'ドメインスポンサー', 'スポンサー', '過去のスポンサー'],
  KK: ['Платина демеуші', 'Алтын демеушілер', 'Серіктес', 'Домен демеушісі', 'Демеушілер', 'Бұрынғы демеушілер'],
  KO: ['플래티넘 후원자', '골드 후원자', '파트너', '도메인 후원자', '후원자', '이전 후원자'],
  KY: ['Платина демөөрчү', 'Алтын демөөрчүлөр', 'Өнөктөш', 'Домен демөөрчүсү', 'Демөөрчүлөр', 'Мурунку демөөрчүлөр'],
  PT: ['Patrocinador platina', 'Patrocinadores ouro', 'Parceiro', 'Patrocinador do domínio', 'Patrocinadores', 'Patrocinadores anteriores'],
  RU: ['Платиновый спонсор', 'Золотые спонсоры', 'Партнёр', 'Спонсор домена', 'Спонсоры', 'Бывшие спонсоры'],
  TA: ['பிளாட்டினம் ஆதரவாளர்', 'தங்க ஆதரவாளர்கள்', 'கூட்டாளர்', 'டொமைன் ஆதரவாளர்', 'ஆதரவாளர்கள்', 'முன்னாள் ஆதரவாளர்கள்'],
  TH: ['ผู้สนับสนุนระดับแพลทินัม', 'ผู้สนับสนุนระดับทอง', 'พันธมิตร', 'ผู้สนับสนุนโดเมน', 'ผู้สนับสนุน', 'ผู้สนับสนุนที่ผ่านมา'],
  TK: ['Platina hemaýatkär', 'Altyn hemaýatkärler', 'Hyzmatdaş', 'Domen hemaýatkäri', 'Hemaýatkärler', 'Öňki hemaýatkärler'],
  TR: ['Platin sponsor', 'Altın sponsorlar', 'İş ortağı', 'Domain sponsoru', 'Sponsorlar', 'Geçmiş sponsorlar'],
  TT: ['Платина спонсор', 'Алтын спонсорлар', 'Партнер', 'Домен спонсоры', 'Спонсорлар', 'Элеккеге спонсорлар'],
  UG: ['پلاتىنا ھامىي', 'ئالتۇن ھامىيلار', 'ھەمكار', 'دائىرە نامى ھامىيسى', 'ھامىيلار', 'بۇرۇنقى ھامىيلار'],
  UK: ['Платиновий спонсор', 'Золоті спонсори', 'Партнер', 'Спонсор домену', 'Спонсори', 'Колишні спонсори'],
  UZ: ['Platina homiy', 'Oltin homiylar', 'Hamkor', 'Domen homiysi', 'Homiylar', 'Sobiq homiylar'],
  VI: ['Nhà tài trợ bạch kim', 'Nhà tài trợ vàng', 'Đối tác', 'Nhà tài trợ tên miền', 'Nhà tài trợ', 'Nhà tài trợ trước đây'],
  ZH: ['铂金赞助商', '金牌赞助商', '合作伙伴', '域名赞助商', '赞助者', '往期赞助者'],
  'ZH-TW': ['白金贊助商', '金牌贊助商', '合作夥伴', '網域贊助商', '個人贊助者', '過往贊助者'],
}

const SINGULAR = { 'Gold Sponsors': 'Gold Sponsor' }

const OTHER_REPOS = {
  'unslop-anything': ['coderabbit', 'browser302', 'atak-domain'],
  sleepytoken: ['coderabbit', 'atak-domain'],
  'safe-anything': ['coderabbit', 'atak-domain'],
  'rea-games': ['coderabbit'],
  'blood-native': ['coderabbit', 'hydralabs', 'atak-domain'],
  rustify: ['coderabbit', 'hydralabs', 'context-mode', 'atak-domain'],
  'is-agent-ready': ['coderabbit', 'atak-domain'],
  'capacitor-foldable': ['coderabbit', 'atak-domain'],
  'angular-anything': ['coderabbit', 'atak-domain'],
}

const THEMES = {
  dark: { text: '#e6edf3', muted: '#9198a1' },
  light: { text: '#1f2328', muted: '#59636e' },
}
const FONT = `font-family="-apple-system, BlinkMacSystemFont, 'Segoe UI', 'Noto Sans', Helvetica, Arial, sans-serif"`
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')

const avatars = new Map()
async function avatar(login) {
  if (!avatars.has(login)) {
    const res = await fetch(`https://github.com/${login}.png?size=200`)
    if (!res.ok) throw new Error(`avatar ${login}: ${res.status}`)
    avatars.set(login, `data:${res.headers.get('content-type')};base64,${Buffer.from(await res.arrayBuffer()).toString('base64')}`)
  }
  return avatars.get(login)
}

const round = (id, href, x, y, size) =>
  `<clipPath id="${id}"><circle cx="${x + size / 2}" cy="${y + size / 2}" r="${size / 2}"/></clipPath><image href="${href}" x="${x}" y="${y}" width="${size}" height="${size}" clip-path="url(#${id})"/>`

async function mark(company, theme, x, y, size, wide = size) {
  if (company.logo) {
    const { viewBox, body } = company.logo(theme)
    return `<svg x="${x + (size - wide) / 2}" y="${y}" width="${wide}" height="${size}" viewBox="${viewBox}" fill="none">${body}</svg>`
  }
  return round('c', company.image ? company.image() : await avatar(company.avatar), x, y, size)
}

const svg = (width, height, title, body) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}" ${FONT}><title>${esc(title)}</title>${body}</svg>\n`

const SHAPES = {
  platinum: { width: 360, height: 120 },
  gold: { width: 190, height: 128, size: 76, font: 16 },
  partner: { width: 190, height: 104, size: 56, wide: 168, font: 14 },
  domain: { width: 190, height: 104, size: 56, wide: 168, font: 14 },
}

async function companyCard(company, theme) {
  const t = THEMES[theme]
  const shape = SHAPES[company.tier]
  if (company.tier === 'platinum') {
    return svg(shape.width, shape.height, company.name, `${await mark(company, theme, 12, 12, 96)}<text x="128" y="75" font-size="42" font-weight="700" fill="${t.text}">${esc(company.name)}</text>`)
  }
  const x = (shape.width - shape.size) / 2
  return svg(
    shape.width,
    shape.height,
    company.name,
    `${await mark(company, theme, x, 8, shape.size, shape.wide)}<text x="${shape.width / 2}" y="${shape.size + 32}" text-anchor="middle" font-size="${shape.font}" font-weight="600" fill="${t.muted}">${esc(company.name)}</text>`,
  )
}

async function peopleCard(people, theme, { size, cell, perRow, font }) {
  const width = 800
  const line = size + font + 34
  const rows = Math.ceil(people.length / perRow)
  let body = ''
  for (const [i, [login, name]] of people.entries()) {
    const row = Math.floor(i / perRow)
    const inRow = Math.min(perRow, people.length - row * perRow)
    const x = width / 2 - (inRow * cell) / 2 + (i - row * perRow) * cell + cell / 2
    const y = 4 + row * line
    body += `${round(`p${i}`, await avatar(login), x - size / 2, y, size)}<text x="${x}" y="${y + size + font + 8}" text-anchor="middle" font-size="${font}" fill="${THEMES[theme].muted}">${esc(name)}</text>`
  }
  return svg(width, rows * line, people.map(([, name]) => name).join(', '), body)
}

const picture = (base, file, width, alt) => `<picture><source media="(prefers-color-scheme: dark)" srcset="${base}/${file}-dark.svg"><img src="${base}/${file}-light.svg" width="${width}" alt="${esc(alt)}"></picture>`

function wall({ base, companies, exa = false, titles }) {
  const [platinum, gold, partner, domain, people, past] = titles
  const title = (text) => `<p align="center"><b>${text}</b></p>`
  const section = (tier, text) => {
    const cards = companies.filter((id) => COMPANIES[id].tier === tier)
    if (!cards.length) return []
    const gold = tier === 'gold' && exa
    const links = cards.map((id) => {
      const { name, link } = COMPANIES[id]
      return `  <a href="${link}" rel="sponsored">${picture(base, id, SHAPES[tier].width, name)}</a>`
    })
    return [title(cards.length + (gold ? 1 : 0) === 1 ? (SINGULAR[text] ?? text) : text), ...(gold ? [EXA] : []), `<p align="center">\n${links.join('\n')}\n</p>`]
  }
  const names = (list) => list.map(([, name]) => name).join(', ')
  return [
    ...section('platinum', platinum),
    ...section('gold', gold),
    ...section('partner', partner),
    ...section('domain', domain),
    title(people), `<p align="center">\n  <a href="${SPONSOR_PAGE}">${picture(base, 'people', 800, names(PEOPLE))}</a>\n</p>`,
    title(past), `<p align="center">\n  <a href="${SPONSOR_PAGE}">${picture(base, 'past', 800, names(PAST))}</a>\n</p>`,
  ].join('\n\n')
}

const START = '<!-- sponsors:start, made by scripts/sponsors.mjs -->'
const END = '<!-- sponsors:end -->'

function put(file, block) {
  const text = readFileSync(file, 'utf8')
  const from = text.indexOf(START)
  const to = text.indexOf(END)
  if (from < 0 || to < from) throw new Error(`${file} has no sponsors block`)
  writeFileSync(file, `${text.slice(0, from + START.length)}\n\n${block}\n\n${text.slice(to)}`)
}

mkdirSync(join(ROOT, WALL), { recursive: true })
for (const theme of Object.keys(THEMES)) {
  for (const [id, company] of Object.entries(COMPANIES)) writeFileSync(join(ROOT, WALL, `${id}-${theme}.svg`), await companyCard(company, theme))
  writeFileSync(join(ROOT, WALL, `people-${theme}.svg`), await peopleCard(PEOPLE, theme, { size: 64, cell: 100, perRow: 8, font: 12 }))
  writeFileSync(join(ROOT, WALL, `past-${theme}.svg`), await peopleCard(PAST, theme, { size: 40, cell: 92, perRow: 8, font: 11 }))
}

const all = Object.keys(COMPANIES)
put(join(ROOT, 'README.md'), wall({ base: WALL, companies: all, exa: true, titles: TITLES.EN }))
for (const file of readdirSync(join(ROOT, 'docs'))) {
  const lang = file.match(/^README_(.+)\.md$/)?.[1]
  if (lang && TITLES[lang]) put(join(ROOT, 'docs', file), wall({ base: WALL.replace('docs/', ''), companies: all, exa: true, titles: TITLES[lang] }))
}

for (const arg of process.argv.slice(2)) {
  const [repo, file] = arg.split('=')
  put(file, wall({ base: RAW, companies: OTHER_REPOS[repo], titles: TITLES.EN }))
}
console.log(`sponsors: ${all.length} companies, ${PEOPLE.length} people, ${PAST.length} past, ${process.argv.length - 2} other repos`)
