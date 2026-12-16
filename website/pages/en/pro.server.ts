import { securityChecks } from '../../lib/proSecurity'
import { proSkills } from '../../lib/proSkills'
import { defineHead } from 'void'
import { LAUNCH, PRO } from '../../lib/pro'

export const head = defineHead(() => ({
  title: 'Pro',
  meta: [
    {
      name: 'description',
      content: `Explore ${securityChecks.length} local security checks with suggested fixes and ${proSkills.length} Rust migration skills. Compare the free CLI with Pro at $${PRO.monthly}/month or $${PRO.yearly}/year or ask about Team.`,
    },
  ],
}))
