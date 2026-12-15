import { securityChecks } from '../../lib/proSecurity'
import { proSkills } from '../../lib/proSkills'
import { CHECKOUT_URL, LAUNCH, PRO, TEAM_SEAT, annualSaving } from '../../lib/pro'
import { CheckIcon } from '../site/icons'
import CopyButton from './CopyButton'

const secondary = 'mt-auto block rounded-md border border-line px-3 py-3 text-center text-sm font-semibold hover:bg-brand-soft'
const plan = 'flex min-w-0 flex-col gap-4 bg-card p-5 sm:p-6 md:row-span-4 md:grid md:grid-rows-subgrid md:p-4 lg:p-7'
const amount = 'font-display text-4xl font-semibold tracking-tight tabular-nums text-fg lg:text-5xl'
const link = 'font-medium text-fg underline underline-offset-4 hover:text-rust'

function Rate({ rate, team = false }: { rate: typeof PRO; team?: boolean }) {
  const unit = team ? 'per developer' : ''
  return (
    <div className="text-sm text-muted">
      <p className="group-has-[#yearly:checked]:hidden">
        <span className={amount}>${rate.monthly}</span>
        <span className="ms-1 inline-block whitespace-nowrap md:max-lg:text-xs">{unit} / month</span>
      </p>
      <p className="hidden group-has-[#yearly:checked]:block">
        <span className={amount}>${rate.yearly}</span>
        <span className="ms-1 inline-block whitespace-nowrap md:max-lg:text-xs">{unit} / year</span>
        <span className="mt-1 block text-good">
          Save ${annualSaving(rate)}
          {team ? ' per developer' : ''} vs. 12 standard monthly payments.
        </span>
      </p>
    </div>
  )
}

function Benefits({ items }: { items: string[] }) {
  return (
    <ul className="mb-1 space-y-2.5 border-t border-line pt-4 text-sm leading-relaxed">
      {items.map((item) => (
        <li key={item} className="flex items-start gap-2.5">
          <CheckIcon className="mt-1 size-4 shrink-0 text-good" />
          {item}
        </li>
      ))}
    </ul>
  )
}

export default function Pricing() {
  return (
    <section aria-labelledby="pricing-title" className="group">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 id="pricing-title" className="font-display text-xl font-semibold tracking-tight sm:text-2xl">
            Rust Anything Pro pricing
          </h2>
          <p className="mt-1 text-sm leading-relaxed text-muted">
            USD. Paid plans renew until you cancel.
          </p>
        </div>
        <fieldset className="flex rounded-lg border border-line bg-card p-1 text-sm">
          <legend className="sr-only">Billing period</legend>
          {['Monthly', 'Yearly'].map((period) => (
            <label
              key={period}
              className="cursor-pointer rounded-md px-4 py-2 font-medium has-checked:bg-fg has-checked:text-bg has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-rust"
            >
              <input
                type="radio"
                name="billing"
                id={period.toLowerCase()}
                value={period.toLowerCase()}
                defaultChecked={period === 'Monthly'}
                className="sr-only"
              />
              {period}
            </label>
          ))}
        </fieldset>
      </div>
      <div className="mt-4 overflow-hidden rounded-xl border border-line bg-card">
        <div className="grid gap-px bg-line md:grid-cols-3">
          <section aria-labelledby="plan-pro" className={`${plan} shadow-[inset_0_3px_var(--rust)]`}>
            <h3 id="plan-pro" className="text-xl font-semibold text-rust">Pro</h3>
            <Rate rate={PRO} />
            <Benefits items={[
              'One developer license for hosted MCP',
              `${securityChecks.length} security checks with suggested fixes`,
              `All ${proSkills.length} migration skills`,
              'Unlimited crate lookups and porting recipes',
              'Claude Code, Codex, Cursor and VS Code',
            ]} />
            <a
              href={CHECKOUT_URL}
              target="_blank"
              rel="noopener noreferrer"
              aria-describedby="checkout-terms"
              className="mt-auto block rounded-md border border-transparent bg-rust px-3 py-3 text-center text-sm font-semibold text-white hover:underline dark:text-[#160a04]"
            >
              Continue to Polar <span aria-hidden="true">↗</span>
              <span className="sr-only"> (opens in a new tab)</span>
            </a>
          </section>
          <div className="bg-card md:order-last md:col-span-3">
            <div id="checkout-terms" className="bg-brand-soft px-5 py-4 text-sm leading-relaxed sm:px-6 lg:px-7">
              <div className="flex flex-wrap items-center gap-x-6 gap-y-2 group-has-[#yearly:checked]:hidden">
                <div className="flex flex-wrap items-center gap-x-2 rounded-md border border-line bg-card ps-3">
                  <code className="font-semibold">{LAUNCH.code}</code>
                  <CopyButton text={LAUNCH.code} label="Copy code" />
                </div>
                <p className="flex-1 basis-96 text-muted">
                  For the first 100 monthly Pro subscribers. If accepted, pay <strong className="text-fg">${LAUNCH.monthly}/month</strong> while subscribed.
                  Confirm the discount on Polar before paying.
                </p>
              </div>
              <p className="hidden group-has-[#yearly:checked]:block">
                Polar opens on monthly. Select <strong>Rust Anything Pro (yearly)</strong> and confirm ${PRO.yearly} per year before paying.
              </p>
            </div>
          </div>
          <section aria-labelledby="plan-team" className={plan}>
            <h3 id="plan-team" className="text-xl font-semibold">Team</h3>
            <Rate rate={TEAM_SEAT} team />
            <Benefits items={[
              'Pro access with Security for each developer',
              'One invoice and flexible seat changes',
              'Priority email support',
              'Custom plans above 25 developers',
            ]} />
            <a
              href="mailto:hello@rustanything.ai?subject=Rust%20Anything%20Pro%20for%20teams"
              className={secondary}
            >
              Email about Team
            </a>
          </section>
          <section aria-labelledby="plan-free" className={plan}>
            <h3 id="plan-free" className="text-xl font-semibold">Free CLI</h3>
            <p className="text-sm text-muted">
              <span className={amount}>$0</span> <span className="ms-1">MIT license</span>
            </p>
            <Benefits items={[
              'Record the original program’s behavior',
              'Compare outputs and run the gate locally',
              'Local MCP server and workflow skill',
              'No account required',
            ]} />
            <a className={secondary} href="/docs/introduction/quick-start">
              Start with the CLI
            </a>
          </section>
        </div>
      </div>
      <div className="mt-5 flex flex-wrap justify-between gap-x-6 gap-y-3 text-sm leading-relaxed text-muted">
        <p>
          Maintain an open-source project? You may qualify for 12 months of Pro at no cost.{' '}
          <a href="#maintainers" className={link}>Check eligibility</a>
        </p>
        <p>
          Already subscribed? <a href="/pro/setup" className={link}>Set up Pro</a>
        </p>
      </div>
    </section>
  )
}
