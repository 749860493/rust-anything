export const MAIL = 'hello@rustanything.ai'
export const mailTo = (subject: string) => `mailto:${MAIL}?subject=${encodeURIComponent(subject)}`

export const SPONSOR_PAGE = {
  path: '/sponsor',
  label: 'Sponsor as a company',
  title: 'Sponsor as a company',
  description:
    'Your logo and link in the READMEs of four open source projects, from $150 a month on GitHub Sponsors. With visitor numbers and how they were counted.',
  card: 'Your logo on four open\u00a0source\u00a0projects',
}

export const OFFER_PAGES = [SPONSOR_PAGE]

export const offerPage = (path: string) => OFFER_PAGES.find((page) => page.path === path)
