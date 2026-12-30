import SpeedBudget from '../../components/pro/SpeedBudget' with { island: 'load' }
import Navbar from '../../components/site/Navbar' with { island: 'load' }
import Pricing from '../../components/pro/Pricing' with { island: 'load' }
import SecurityChecks from '../../components/pro/SecurityChecks' with { island: 'load' }
import LookupDemo from '../../components/pro/LookupDemo'
import SampleVerdict from '../../components/pro/SampleVerdict'
import CheckoutExample from '../../components/pro/CheckoutExample'
import SkillCatalog from '../../components/pro/SkillCatalog'
import Faq from '../../components/pro/Faq'
import ProPage from '../../components/pro/ProPage'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'
import * as vi from '../../lib/vi/pro'
import { security } from '../../lib/vi/proSecurity'
import { catalog } from '../../lib/vi/proSkills'

const LOCALE = 'vi'

export default function Pro() {
  const m = messages(LOCALE)
  return (
    <ProPage
      t={vi.page}
      locale={LOCALE}
      navbar={<Navbar currentPath="/vi/pro" locale={LOCALE} ui={m.ui} nav={localizedNav(LOCALE)} />}
      pricing={<Pricing t={vi.pricing} locale={LOCALE} />}
      budget={<SpeedBudget t={vi.budget} locale={LOCALE} />}
      sample={<SampleVerdict t={vi.sampleText} sample={vi.sample} locale={LOCALE} />}
      security={<SecurityChecks t={security} locale={LOCALE} />}
      lookup={<LookupDemo t={vi.lookup} />}
      study={<CheckoutExample t={vi.checkout} locale={LOCALE} />}
      skills={<SkillCatalog t={catalog} locale={LOCALE} />}
      faq={<Faq t={vi.faqText} questions={vi.questions} locale={LOCALE} />}
    />
  )
}
