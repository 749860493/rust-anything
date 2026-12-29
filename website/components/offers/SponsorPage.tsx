import type { ReactNode } from 'react'
import { mailTo } from '../../lib/offers'
import { PROJECTS, SPONSOR, SPONSORS_URL } from '../../lib/sponsor'
import Rich from '../Rich'
import OfferPage from './OfferPage'
import OutLink from './OutLink'
import ReadmePicture from './ReadmePicture'
import { Cell, count, Figures, Points, Price, Row, Story } from './parts'
import { buy, h2, h2Small, link, links, primary, secondary, strong } from './styles'

export default function SponsorPage({ navbar }: { navbar: ReactNode }) {
  const { first, others, counted, never, talk } = SPONSOR
  return (
    <OfferPage
      navbar={navbar}
      title={SPONSOR.title}
      intro={<Rich text={SPONSOR.intro} />}
      actions={
        <>
          <a href="#first" className={primary}>What it costs</a>
          <a href={mailTo('Sponsor as a company')} className={link}>Write to us</a>
        </>
      }
      aside={
        <Story title={SPONSOR.visitors} text={<>{SPONSOR.source} <a href="#counted">{counted.title}</a></>}>
          <Figures items={PROJECTS.slice(0, 3).map(({ name, visitors }) => [name, count(visitors)])} />
        </Story>
      }
    >
      <section
        id="first"
        aria-labelledby="first-title"
        className="mb-5 grid scroll-mt-24 gap-8 rounded-xl border border-rust bg-card p-5 sm:p-8 lg:grid-cols-2 lg:gap-14"
      >
        <div>
          <h2 id="first-title" className={h2}>{first.title}</h2>
          <div className="mt-4"><Price usd={first.price} per="/ month" size="text-6xl lg:text-7xl" /></div>
          <p className="mt-4 mb-5 max-w-md text-lg leading-relaxed">{first.text}</p>
          <div className="max-w-md">
            <Points items={first.points} />
            <div className="mt-6">
              <OutLink href={SPONSORS_URL} className={buy}>Choose ${first.price} a month on GitHub</OutLink>
            </div>
          </div>
          <p className="mt-3 max-w-md text-sm leading-relaxed text-muted">{first.note}</p>
        </div>
        <ReadmePicture caption={SPONSOR.picture} />
      </section>
      <Row columns="md:grid-cols-2">
        {others.map(({ price, title, text }) => (
          <Cell key={price} id={`place-${price}`} title={title}>
            <Price usd={price} per="/ month" />
            <p className="max-w-md leading-relaxed text-muted">{text}</p>
            <div className="mt-auto max-w-md pt-1">
              <OutLink href={SPONSORS_URL} className={secondary}>Choose ${price} a month on GitHub</OutLink>
            </div>
          </Cell>
        ))}
      </Row>
      <section
        id="counted"
        aria-labelledby="counted-title"
        className="mt-12 grid scroll-mt-24 items-start gap-7 border-t border-line pt-10 lg:grid-cols-2 lg:gap-14"
      >
        <div>
          <h2 id="counted-title" className={h2}>{counted.title}</h2>
          <div className={`mt-4 max-w-xl space-y-3 text-[15px] leading-relaxed text-muted ${strong}`}>
            {counted.text.map((text) => (
              <p key={text}><Rich text={text} /></p>
            ))}
          </div>
        </div>
        <div>
          <table aria-label={counted.table} className="w-full border-y border-line text-left text-[13px] leading-snug sm:text-[15px]">
            <thead>
              <tr className="border-b border-line align-bottom text-muted">
                {counted.head.map(([label, time], i) => (
                  <th key={label} scope="col" className={`py-3 font-medium ${i ? 'ps-3 text-right' : ''}`}>
                    {label} <span className="block font-normal">{time} </span>
                  </th>
                ))}
              </tr>
            </thead>
            <tbody className="divide-y divide-line tabular-nums">
              {PROJECTS.map(({ name, repo, visitors, downloads }) => (
                <tr key={name}>
                  <th scope="row" className="py-3 font-normal">
                    <a href={`https://github.com/erkamyaman/${repo}`} className={link}>{name}</a>
                  </th>
                  <td className="ps-3 text-right">{count(visitors)}</td>
                  <td className="ps-3 text-right">{count(downloads)}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <p className="mt-3 text-sm leading-relaxed text-muted">{counted.extra}</p>
        </div>
      </section>
      <div className="mt-12 grid gap-10 border-t border-line pt-10 lg:grid-cols-2 lg:gap-14">
        <section aria-labelledby="never-title">
          <h2 id="never-title" className={h2Small}>{never.title}</h2>
          <p className="mt-3 max-w-xl leading-relaxed text-muted">{never.text}</p>
        </section>
        <section aria-labelledby="talk-title">
          <h2 id="talk-title" className={h2Small}>{talk.title}</h2>
          <p className={`mt-3 max-w-xl leading-relaxed text-muted ${links}`}><Rich text={talk.text} /></p>
        </section>
      </div>
    </OfferPage>
  )
}
