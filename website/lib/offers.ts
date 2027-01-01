import { COMPANY_QUESTIONS } from './companies.ts'
import { COMPANY_PACK } from './pro.ts'

export const MAIL = 'hello@rustanything.ai'
export const mailTo = (subject: string) => `mailto:${MAIL}?subject=${encodeURIComponent(subject)}`

type OfferPage = {
  path: string
  label: string
  title: string
  description: string
  card: string
  questions?: { q: string; a: string }[]
}

export const COMPANY_PAGE: OfferPage = {
  path: '/companies',
  label: 'Company pack',
  title: 'Company pack for moving to Rust',
  description: `For a team that moves a program to Rust with its own coding agent: skills, library notes and a handover that stays. One company, two ports, $${COMPANY_PACK} once.`,
  card: 'Move your program to Rust. Your\u00a0team\u00a0keeps\u00a0the\u00a0handover.',
  questions: COMPANY_QUESTIONS,
}

export const SPONSOR_PAGE: OfferPage = {
  path: '/sponsor',
  label: 'Sponsor as a company',
  title: 'Sponsor as a company',
  description:
    'Your logo and link in the READMEs of four open source projects, from $150 a month on GitHub Sponsors. With visitor numbers and how they were counted.',
  card: 'Your logo on four open\u00a0source\u00a0projects',
}

export const OFFER_PAGES = [COMPANY_PAGE, SPONSOR_PAGE]

export const offerPage = (path: string) => OFFER_PAGES.find((page) => page.path === path)
