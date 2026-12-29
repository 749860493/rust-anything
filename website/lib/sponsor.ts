export const SPONSORS_URL = 'https://github.com/sponsors/erkamyaman?frequency=recurring'

export const PROJECTS = [
  { name: 'Rust Anything', repo: 'rust-anything', visitors: 19372, downloads: 20075 },
  { name: 'Unslop Anything', repo: 'unslop-anything', visitors: 15794, downloads: 20137 },
  { name: 'Safe Anything', repo: 'safe-anything', visitors: 1497, downloads: 3320 },
  { name: 'Angular Anything', repo: 'angular-anything', visitors: 36, downloads: 902 },
]

export const SPONSOR = {
  title: 'Your logo on four open source projects',
  intro:
    'Rust Anything, Unslop Anything, Safe Anything and Angular Anything are free tools for developers, made by [Erkam Yaman](/about). A sponsor gets a logo and a link in the README of each one, the page people see when they open a project on GitHub.',
  visitors: 'Visitors on GitHub in 14 days',
  source: 'GitHub’s own count, up to 29 December 2026.',
  first: {
    price: 200,
    title: 'Your logo first',
    text: 'At the top of the Sponsors section in all four READMEs, above every other sponsor.',
    points: [
      'One company at a time. [Ask us](mailto:hello@rustanything.ai?subject=The%20first%20place) if it is free before you pay.',
      'Your logo links to your site.',
      'A thank-you post on X and LinkedIn when you join.',
      'You pay on GitHub Sponsors and can stop any month.',
    ],
    note: 'Then send us your logo, for light and dark pages, and your link.',
  },
  others: [
    {
      price: 150,
      title: 'Your logo next to the others',
      text: 'In the same section of all four READMEs, below the first place. With the thank-you post.',
    },
    {
      price: 500,
      title: 'Your logo at the top of Rust Anything',
      text: 'At the top of the Rust Anything README, where nobody is today. It includes the first place in all four, so ask us before you pay.',
    },
  ],
  picture:
    'The companies in the Rust Anything README on 29 December 2026, near the end of that page. We added the dashed box. The logos show how a place looks. They are not a recommendation. In the other three READMEs the section is shorter.',
  counted: {
    title: 'How we counted',
    text: [
      '**Visitors.** This is GitHub’s own count of different visitors in the 14 days up to 29 December 2026. Somebody who opens two projects is counted twice, so do not add the numbers up. GitHub does not say who they are.',
      '**Downloads.** npm is one place where developers get the tools. This is its own count from 28 November to 27 December 2026. Machines download there too, so it is not a number of people.',
      '**Clicks.** Clicks on a logo are not measured yet.',
    ],
    table: 'Visitors and downloads for each project',
    head: [
      ['Project', ''],
      ['Visitors', 'in 14 days'],
      ['npm downloads', 'in 30 days'],
    ],
    extra:
      'Angular Anything is small and new, from the end of November 2026. Our fifth tool, sleepytoken, had 11,679 visitors and 4,226 downloads in the same time. It is not part of these places.',
  },
  never: {
    title: 'What is not for sale',
    text: 'Guides, reviews, recommendations and referral banners. The docs hold one sponsored guide, for Neon, and it says so. We sell no more of them.',
  },
  talk: {
    title: 'Want to talk first?',
    text: 'Write to [hello@rustanything.ai](mailto:hello@rustanything.ai). It goes to Erkam, who makes these tools.',
  },
}
