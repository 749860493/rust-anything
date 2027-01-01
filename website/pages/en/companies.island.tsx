import Navbar from '../../components/site/Navbar' with { island: 'load' }
import CompaniesPage from '../../components/offers/CompaniesPage'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'

export default function Companies() {
  return (
    <CompaniesPage
      navbar={<Navbar currentPath="/companies" locale="en" ui={messages('en').ui} nav={localizedNav('en')} />}
    />
  )
}
