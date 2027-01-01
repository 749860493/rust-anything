import { defineHead } from 'void'
import { COMPANY_PAGE } from '../../lib/offers'

export const head = defineHead(() => ({
  title: COMPANY_PAGE.title,
  meta: [{ name: 'description', content: COMPANY_PAGE.description }],
}))
