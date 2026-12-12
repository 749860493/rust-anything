import { defineHead } from 'void'
import { PRO } from '../../lib/pro'

export const head = defineHead(() => ({
  title: 'Pro',
  meta: [
    {
      name: 'description',
      content: `Look up Rust alternatives for npm and PyPI packages through hosted MCP. Compare the free CLI with Pro at $${PRO.monthly}/month or $${PRO.yearly}/year and Team pricing.`,
    },
  ],
}))
