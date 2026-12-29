import pages from '@void/md/pages'
import { publicPath } from './nav'

export interface Post {
  path: string
  title: string
  description: string
  date: string
  image: string
}

export const BLOG = {
  path: '/blog',
  title: 'Blog',
  description: "Stories from porting real code to Rust: what matched, what didn't and how I found out.",
}

export const posts: Post[] = pages
  .filter((page) => page.path.startsWith('/en/blog/'))
  .map((page) => ({ ...(page.frontmatter as Omit<Post, 'path'>), path: publicPath(page.path) }))
  .sort((a, b) => b.date.localeCompare(a.date))

export const postAt = (path: string) => posts.find((post) => post.path === path)

export const longDate = (date: string) =>
  new Intl.DateTimeFormat('en-GB', { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(date))
