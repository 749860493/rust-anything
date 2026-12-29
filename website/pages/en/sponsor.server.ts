import { defineHead } from 'void'
import { SPONSOR_PAGE } from '../../lib/offers'

export const head = defineHead(() => ({
  title: SPONSOR_PAGE.title,
  meta: [{ name: 'description', content: SPONSOR_PAGE.description }],
}))
