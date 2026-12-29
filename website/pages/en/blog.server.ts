import { defineHead } from 'void'
import { BLOG } from '../../lib/blog'

export const head = defineHead(() => ({
  title: BLOG.title,
  meta: [{ name: 'description', content: BLOG.description }],
}))
