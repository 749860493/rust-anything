import { proSkills } from '../../lib/proSkills'
import { defineHead } from 'void'
import { PRO } from '../../lib/pro'

export const head = defineHead(() => ({
  title: 'Pro',
  meta: [
    {
      name: 'description',
      content: `Explore 4 local security checks and ${proSkills.length} Rust migration skills. Compare the free CLI with Pro at $${PRO.monthly}/month or $${PRO.yearly}/year and Team pricing.`,
    },
  ],
}))
