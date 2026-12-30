import { defineHead } from 'void'
import { securityChecks } from '../../lib/proSecurity'
import { proSkills } from '../../lib/proSkills'
import { LAUNCH, PRO } from '../../lib/pro'

export const head = defineHead(() => ({
  title: 'Harga Rust Anything Pro dan estimasi migrasi ke Rust',
  meta: [
    {
      name: 'description',
      content: `Estimasi percepatan dan biaya token, ${proSkills.length} skill migrasi, dan ${securityChecks.length} pemeriksaan keamanan. Mulai $${LAUNCH.monthly} per bulan, atau sekali bayar $${PRO.days90} untuk 90 hari dengan kartu, Apple Pay, atau Google Pay.`,
    },
  ],
}))
