import { defineHead } from 'void'
import { securityChecks } from '../../lib/proSecurity'
import { proSkills } from '../../lib/proSkills'
import { LAUNCH, PRO } from '../../lib/pro'

export const head = defineHead(() => ({
  title: 'Rust Anything Pro: bảng giá và ước tính chuyển đổi sang Rust',
  meta: [
    {
      name: 'description',
      content: `Ước tính mức tăng tốc và chi phí token, ${proSkills.length} skill chuyển đổi và ${securityChecks.length} bài kiểm tra bảo mật. Từ $${LAUNCH.monthly} mỗi tháng, hoặc trả một lần $${PRO.days90} cho 90 ngày bằng thẻ quốc tế, Apple Pay hoặc Google Pay.`,
    },
  ],
}))
