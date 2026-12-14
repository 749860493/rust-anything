import { proSkills } from '../../lib/proSkills'
import { defineHead } from 'void'
import { PRO } from '../../lib/pro'

export const head = defineHead(() => ({
  title: 'Pro',
  meta: [
    {
      name: 'description',
      content: `Explore ${proSkills.length} Rust migration skills, check for missed inputs and see a sample report. Compare the free CLI with Pro at $${PRO.monthly}/month or $${PRO.yearly}/year and Team pricing.`,
    },
  ],
}))
