import Navbar from '../../components/site/Navbar' with { island: 'load' }
import SponsorPage from '../../components/offers/SponsorPage'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'

export default function Sponsor() {
  return (
    <SponsorPage
      navbar={<Navbar currentPath="/sponsor" locale="en" ui={messages('en').ui} nav={localizedNav('en')} />}
    />
  )
}
