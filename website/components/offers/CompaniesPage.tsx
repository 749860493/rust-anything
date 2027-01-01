import type { ReactNode } from 'react'
import { COMPANY, COMPANY_QUESTIONS } from '../../lib/companies'
import { mailTo } from '../../lib/offers'
import { COMPANY_CHECKOUT, COMPANY_PACK } from '../../lib/pro'
import Rich from '../Rich'
import OfferPage from './OfferPage'
import OutLink from './OutLink'
import { Points, Questions } from './parts'
import { buy, h2, link, links, primary } from './styles'

const section = 'mt-14 grid items-start gap-7 border-t border-line pt-12 lg:grid-cols-3 lg:gap-x-10'

function PackCard({ id }: { id: string }) {
  const { name, once, text, closed, write, vat } = COMPANY.card
  return (
    <section aria-labelledby={id} className="rounded-xl border border-line bg-card p-5 sm:p-8">
      <h2 id={id} className="text-xl font-semibold">{name}</h2>
      <p className="mt-2 font-display text-2xl font-semibold">
        <span className="text-6xl tracking-tight tabular-nums lg:text-7xl">${COMPANY_PACK}</span> {once}
      </p>
      <p className="mt-4 mb-6 leading-relaxed">{text}</p>
      {COMPANY_CHECKOUT ? (
        <>
          <OutLink href={COMPANY_CHECKOUT} className={buy}>{COMPANY.card.buy}</OutLink>
          <p className={`mt-3 text-sm leading-relaxed text-muted ${links}`}><Rich text={vat} /></p>
        </>
      ) : (
        <>
          <p className="mb-4 text-[15px] leading-relaxed text-muted">{closed}</p>
          <a href={mailTo('Company pack')} className={`block text-center text-sm font-semibold ${primary}`}>{write}</a>
        </>
      )}
    </section>
  )
}

function PageRows({ items, big = false }: { items: string[][]; big?: boolean }) {
  return items.map(([label, value], i) => (
    <tr key={label} className="align-baseline">
      <th scope="row" className="w-24 py-1.5 pe-2 font-normal text-muted sm:w-28">{label}</th>
      <td className={big ? `py-1 font-display text-2xl font-semibold sm:text-3xl ${i ? 'text-bad' : ''}` : 'py-1.5'}>
        <Rich text={value} />
      </td>
    </tr>
  ))
}

function RealPage() {
  const { file, entries, caption } = COMPANY.page
  return (
    <figure id="page" className="min-w-0 lg:col-span-2">
      <div className="divide-y divide-line rounded-xl border border-line bg-card px-5 sm:px-8">
        <p className="py-4 font-mono text-sm">{file}</p>
        {entries.map(({ part, title, rows, answers, more }) => (
          <div key={part} className="py-7">
            <h3 className="font-display text-2xl font-semibold">{part}</h3>
            <p className="mt-2 mb-4 text-lg font-medium [&_code]:text-[17px]"><Rich text={title} /></p>
            <table className="w-full text-left text-[15px] leading-relaxed [&_code]:font-mono [&_code]:text-[13px] [&_code]:whitespace-nowrap">
              <tbody>
                <PageRows items={rows} />
                <PageRows items={answers ?? []} big />
                <PageRows items={more ?? []} />
              </tbody>
            </table>
          </div>
        ))}
      </div>
      <figcaption className={`mt-3 max-w-2xl text-sm leading-relaxed text-muted ${links}`}><p><Rich text={caption} /></p></figcaption>
    </figure>
  )
}

function Rows({ items }: { items: string[][] }) {
  return (
    <div className="divide-y divide-line lg:col-span-2">
      {items.map(([title, ...texts]) => (
        <div key={title} className="grid gap-x-8 gap-y-2 py-6 first:pt-0 last:pb-0 sm:grid-cols-[10rem_1fr]">
          <h3 className="text-lg font-semibold">{title}</h3>
          <div className={`space-y-2 leading-relaxed text-muted ${links}`}>
            {texts.map((text) => <p key={text}><Rich text={text} /></p>)}
          </div>
        </div>
      ))}
    </div>
  )
}

export default function CompaniesPage({ navbar }: { navbar: ReactNode }) {
  const { title, intro, look, keeps, inside, tested, questions, needs } = COMPANY
  return (
    <OfferPage
      navbar={navbar}
      title={title.map((line) => <span key={line} className="block">{line} </span>)}
      intro={intro}
      actions={<a href="#page" className={link}>{look}</a>}
      aside={<PackCard id="price" />}
    >
      <section aria-labelledby="keeps-title" className={section}>
        <div>
          <h2 id="keeps-title" className={h2}>{keeps.title}</h2>
          <p className="mt-4 mb-5 leading-relaxed text-muted">{keeps.text}</p>
          <Points items={keeps.points} />
        </div>
        <RealPage />
      </section>
      <section aria-labelledby="inside-title" className={section}>
        <h2 id="inside-title" className={h2}>{inside.title}</h2>
        <Rows items={inside.rows} />
      </section>
      <section aria-labelledby="tested-title" className={section}>
        <h2 id="tested-title" className={h2}>{tested.title}</h2>
        <Rows items={tested.rows} />
      </section>
      <section aria-labelledby="questions-title" className={section}>
        <h2 id="questions-title" className={h2}>{questions}</h2>
        <div className="lg:col-span-2"><Questions items={COMPANY_QUESTIONS} /></div>
      </section>
      <div className="mt-14 grid items-center gap-7 border-t border-line pt-12 lg:grid-cols-[1.4fr_1fr] lg:gap-10">
        <section aria-labelledby="needs-title">
          <h2 id="needs-title" className={`mb-5 ${h2}`}>{needs.title}</h2>
          <Points items={needs.points} />
        </section>
        <PackCard id="price-again" />
      </div>
    </OfferPage>
  )
}
