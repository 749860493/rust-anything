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
import * as id from '../../lib/id/pro'
import { security } from '../../lib/id/proSecurity'
import { catalog } from '../../lib/id/proSkills'

const LOCALE = 'id'

export default function Pro() {
  const m = messages(LOCALE)
  return (
    <ProPage
      t={id.page}
      locale={LOCALE}
      navbar={<Navbar currentPath="/id/pro" locale={LOCALE} ui={m.ui} nav={localizedNav(LOCALE)} />}
      pricing={<Pricing t={id.pricing} locale={LOCALE} />}
      budget={<SpeedBudget t={id.budget} locale={LOCALE} />}
      sample={<SampleVerdict t={id.sampleText} sample={id.sample} locale={LOCALE} />}
      security={<SecurityChecks t={security} locale={LOCALE} />}
      lookup={<LookupDemo t={id.lookup} />}
      study={<CheckoutExample t={id.checkout} locale={LOCALE} />}
      skills={<SkillCatalog t={catalog} locale={LOCALE} />}
      faq={<Faq t={id.faqText} questions={id.questions} locale={LOCALE} />}
    />
  )
}
