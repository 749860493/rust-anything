import type { PRO_SEARCH } from '../proSearch'
import { security } from './proSecurity'
import { catalog } from './proSkills'

export const PRO_SEARCH_ID: typeof PRO_SEARCH = {
  pro: {
    title: 'Rust Anything Pro',
    description: 'Rentang percepatan, skill migrasi, harga, dan cara membayar',
    body: 'harga biaya beli bayar pembayaran kartu kredit kartu debit langganan bulanan 90 hari tahunan perpanjang batal pembatalan pengembalian dana refund invoice tagihan paket tim perusahaan percepatan biaya token studi kasus skill migrasi Visa Mastercard American Express Discover Apple Pay Google Pay pricing',
  },
  security: {
    title: 'Pemeriksaan dan perbaikan keamanan Pro',
    description: 'Pemeriksaan lokal untuk izin, data privat, penanganan permintaan, dan berkas rilis',
    body: 'keamanan izin sesi event ganda log sensitif security_list security_get ' + Object.entries(security.names).flat().join(' '),
  },
  setup: {
    title: 'Siapkan Pro',
    description: 'Hubungkan client MCP-mu',
    body: 'siapkan penyiapan pasang pengaturan lisensi setup license key client MCP Claude Code Codex Cursor VS Code',
  },
  verify: {
    title: 'Cara verifikasi (bahasa Inggris)',
    description: 'Bagaimana setiap port diperiksa',
    body: 'verifikasi periksa port fallback pengukuran verify',
  },
  skill: 'Skill Rust Anything Pro',
  skills: Object.entries(catalog.skills).map(([id, { title, description }]) => ({ id, title, description })),
}
