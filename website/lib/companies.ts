import { COMPANY_CHECKOUT, COMPANY_PACK, LIBRARIES, PRO } from './pro.ts'
import { securityChecks } from './proSecurity.ts'
import { proSkills } from './proSkills.ts'

export const COMPANY_QUESTIONS = [
  {
    q: 'How many people can use it?',
    a: 'Everybody in your company who works on the two ports.',
  },
  {
    q: 'What counts as a port?',
    a: 'One repository, or one folder of it, that you build and release as one program. The [license](/companies/license) has an example.',
  },
  {
    q: 'What happens after 12 months?',
    a: 'The online service and the updates end. Everything in your repository stays and keeps working.',
  },
  {
    q: 'Where does our code go?',
    a: 'Not to me. The online service gets your key, package names, search terms and measurements. Your agent sends what it reads to its AI provider.',
  },
  {
    q: 'Do we get an invoice with our VAT number?',
    a: 'Yes, from Polar, which takes the payment. Enter the number at checkout. It cannot be added later.',
  },
  {
    q: 'Do you port it for us?',
    a: 'No, your coding agent does. The pack is files and the online service, without calls or training. If something in it is wrong, [write to me](mailto:hello@rustanything.ai?subject=Company%20pack).',
  },
  {
    q: 'Which languages does it cover?',
    a: 'The library notes cover JavaScript, Python, Java, Go, PHP, C# and Ruby. For others, [write to me](mailto:hello@rustanything.ai?subject=Company%20pack) first.',
  },
  {
    q: 'What if our old program no longer runs?',
    a: 'Then nobody can ask it, and the handover is not for you. One running copy is enough.',
  },
  {
    q: 'Is there a smaller plan for one person?',
    a: `Yes, [Pro](/pro) has the online service and the skills, but no handover. $${PRO.days90} once for 90 days.`,
  },
]

export const COMPANY = {
  title: ['Move your program to Rust.', 'Keep a handover your team can read.'],
  intro:
    'For teams new to Rust. Your coding agent does the work, and the pack tells it how. Your team keeps pages that say how the program behaves and why.',
  look: 'See a real page',
  card: {
    name: 'Rust Anything company pack',
    once: 'once',
    text: 'One company, two programs, any number of people. Nothing renews.',
    buy: `Get the company pack for $${COMPANY_PACK}`,
    vat: 'Enter your VAT number at checkout. It cannot be added later. Please read the [license](/companies/license) first.',
    closed: 'Not on sale yet. Write to me and I’ll tell you when it is.',
    write: 'Write to me',
  },
  keeps: {
    title: 'What your team keeps',
    text: 'Every sentence about behavior has a real answer of the old program behind it.',
    points: [
      '**The pages.** What moved where, how old and new differ and why, how to change a rule, how to go back.',
      '**A skill.** It tells your coding agent what it must not break.',
      '**A check.** It turns red when a page is out of date.',
    ],
  },
  page: {
    file: 'HANDOVER.md',
    entries: [
      {
        part: 'Differences that stay',
        title: 'After `removeAt` and `add` the search returns the wrong items',
        rows: [
          ['list', 'apple pie, banana split, cherry tart'],
          ['calls', "`search('apple')`, `removeAt(0)`, `add('zebra cake')`, `search('banana')`"],
        ],
        answers: [
          ['Fuse.js (old)', 'banana split'],
          ['Rust (new)', 'cherry tart'],
        ],
        more: [
          ['reached', 'any app that changes its list between two searches'],
          ['advice', 'fix'],
          ['decided', 'open'],
        ],
      },
      {
        part: 'Looks wrong and is meant',
        title: '1 to the power of infinity is not a number',
        rows: [
          ['code', '`crate/src/port.rs` `js_pow`'],
          ['why', 'JavaScript says so. Rust would answer 1.'],
        ],
      },
    ],
    caption:
      'Two of 31 entries, shortened, from my own port of Fuse.js. It had passed 9,240 recorded calls. The search is now [fixed](https://github.com/erkamyaman/fuse-rs/commit/47aaf52).',
  },
  inside: {
    title: 'What is inside',
    rows: [
      [
        'Before the port',
        'The online [Pro service](/pro) for 12 months, one key for the company.',
        `Which Rust library replaces yours and where the answers differ, for ${LIBRARIES} libraries and built-ins.`,
        `${securityChecks.length} security checks. Speedup range and token cost for Python, JavaScript and TypeScript.`,
      ],
      [
        'During the port',
        `All ${proSkills.length} Pro skills, the library notes and the recipes, as files in your repository.`,
        'Which AI model to use and what it costs, from my own test of 12 models.',
      ],
      [
        'After the port',
        'The handover, for both ports.',
        'Updates for 12 months by download.',
      ],
    ],
  },
  tested: {
    title: 'What I tested, and what I did not',
    rows: [
      [
        'Tested',
        'The handover, on my own ports from Python and from JavaScript. In Fuse.js it found a crash that a simple question to the same AI model missed, one run each.',
      ],
      ['Not tested', 'Other languages, and programs of other companies.'],
      [
        'Not promised',
        'The handover does not prove that a port is right. On my ports, coding agents could also work without it. It is for the people who must know what was asked, what differs and who decided.',
      ],
    ],
  },
  questions: 'Questions',
  needs: {
    title: 'What you need',
    points: [
      'The old program, still running somewhere.',
      'A coding agent such as Claude Code. Its tokens cost extra.',
      'The free [Rust Anything CLI](/docs/introduction/install).',
    ],
  },
}

export function companyOffers() {
  if (!COMPANY_CHECKOUT) return []
  return [
    {
      '@type': 'Product',
      name: COMPANY.card.name,
      url: 'https://rustanything.ai/companies',
      image: 'https://rustanything.ai/og/companies.png',
      brand: { '@type': 'Brand', name: 'Rust Anything' },
      description: COMPANY.card.text,
      offers: {
        '@type': 'Offer',
        price: COMPANY_PACK,
        priceCurrency: 'USD',
        url: COMPANY_CHECKOUT,
        availability: 'https://schema.org/InStock',
      },
    },
  ]
}
