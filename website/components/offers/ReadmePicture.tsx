import coderabbit from '../../../docs/assets/sponsors/company-light.svg'
import coderabbitDark from '../../../docs/assets/sponsors/company-dark.svg'
import hydralabs from '../../../docs/assets/sponsors/hydralabs-light.svg'
import hydralabsDark from '../../../docs/assets/sponsors/hydralabs-dark.svg'
import neon from '../../../docs/assets/sponsors/neon-light.svg'
import neonDark from '../../../docs/assets/sponsors/neon-dark.svg'

const CARDS = [
  { name: 'CodeRabbit', light: coderabbit, dark: coderabbitDark },
  { name: 'HydraLabs', light: hydralabs, dark: hydralabsDark },
  { name: 'Neon', light: neon, dark: neonDark },
]

export default function ReadmePicture({ caption }: { caption: string }) {
  return (
    <figure className="min-w-0">
      <div className="rounded-lg border border-line bg-bg px-5 pt-4 pb-5">
        <p className="border-b border-line pb-2 text-lg font-semibold">Sponsors</p>
        <p className="mt-4 rounded-md border-2 border-dashed border-rust py-5 text-center font-display text-2xl font-semibold text-rust">
          Your logo
        </p>
        {CARDS.map(({ name, light, dark }) => (
          <div key={name} className="mt-3">
            <img src={light} width={800} height={190} alt={name} className="mx-auto h-auto w-full max-w-[350px] dark:hidden" />
            <img src={dark} width={800} height={190} alt={name} className="mx-auto hidden h-auto w-full max-w-[350px] dark:block" />
          </div>
        ))}
        <div className="mt-3 text-center text-xs text-muted">
          <img src="/brands/exa.svg" width={34} height={32} alt="" className="mx-auto dark:hidden" />
          <img src="/brands/exa-dark.svg" width={34} height={32} alt="" className="mx-auto hidden dark:block" />
          <p className="mt-2">
            Sponsored by <strong className="text-fg">Exa</strong>, the search engine for AI.
          </p>
        </div>
      </div>
      <figcaption className="mt-3 text-sm leading-relaxed text-muted"><p>{caption}</p></figcaption>
    </figure>
  )
}
