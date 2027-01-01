import type { PAGE_TEXT } from '../../components/pro/ProPage'
import type { PricingText } from '../../components/pro/Pricing'
import type { BUDGET_TEXT } from '../../components/pro/SpeedBudget'
import type { SAMPLE_TEXT } from '../../components/pro/SampleVerdict'
import type { LOOKUP_TEXT } from '../../components/pro/LookupDemo'
import type { CHECKOUT_TEXT } from '../../components/pro/CheckoutExample'
import type { FAQ_TEXT } from '../../components/pro/Faq'
import type { SETUP_TEXT } from '../../components/pro/SetupGuide'
import type { SETUP_PAGE_TEXT } from '../../components/pro/SetupPage'
import type { PRO_FAQ } from '../proFaq'
import type { Sample } from '../proSample'

const button = { copied: 'Tersalin', manual: 'Pilih teksnya, lalu salin secara manual' }

export const page: typeof PAGE_TEXT = {
  title: 'Layakkah kodemu ditulis ulang dalam Rust?',
  intro:
    'Kamu bisa mengukurnya gratis. Pro menambahkan rentang percepatan yang realistis dan biaya token sebelum kamu mulai. {launch} per bulan, atau sekali bayar {days90} untuk 90\u00a0hari.',
  sample: 'Lihat contoh',
  measure: 'Ukur gratis (panduan berbahasa Inggris)',
  card: {
    title: 'Contoh: job Python, 62% waktunya di satu fungsi',
    free: 'Maksimal (gratis)',
    pro: 'Realistis (Pro)',
    cost: 'Biaya token (Pro)',
    text: 'Di TypeScript, angka yang sama menghasilkan 0.51–1.41×. Versi Rust-nya bahkan bisa lebih lambat dari aslinya.',
  },
  worth: {
    title: 'CLI menjawab “Worth a closer look”?',
    intro:
      'Artinya layak ditinjau lebih jauh. Cari tahu fungsi mana yang bisa mencapai targetmu. [Bandingkan jawaban versi gratis dan Pro](#sample-answer) untuk satu job Python. Kalau CLI gratis menyarankan untuk tetap memakai aslinya, cukup sampai di situ.',
    points: [
      [
        'Rentang percepatan yang realistis',
        'untuk setiap rencana, di bawah batas atas hasil pengukuran, berdasarkan port yang sudah tercatat untuk bahasa pemrogramanmu.',
      ],
      [
        'Biaya token dan persentase port yang lulus',
        'dari port berukuran serupa buatan agen, jadi kamu tahu anggarannya sebelum mulai.',
      ],
      [
        'Fungsi yang paling banyak memakan waktu, satu aplikasi CLI utuh, atau server HTTP.',
        'Untuk aplikasi utuh, waktu startup dan memori runtime ikut dihitung.',
      ],
      ['Nama fungsi dan berkas tetap di komputermu.', 'Yang dikirim hanya ID anonim seperti u1, angka, dan nama package publik.'],
    ],
    start:
      'Mulai gratis dengan `rust-anything worth-it . -- python3 bench.py`. Ganti perintah setelah `--` dengan workload-mu.',
    privacy:
      'Estimasi Pro memakai ID anonim, ukuran, porsi waktu eksekusi, dan nama package publik. Kode sumber, nama berkas, dan nama fungsi tetap di komputermu. Kamu bisa memeriksa permintaannya sebelum dikirim. Beberapa bahasa pemrograman belum punya cukup port tercatat untuk diestimasi.',
    how: 'Bagaimana kesimpulannya dibuat (bahasa Inggris)',
    assess: 'Penilaian di Rustify (bahasa Inggris)',
    alt: 'Rustify menampilkan penilaian Pro untuk contoh proyek Python',
    caption: 'Halaman Assess (Penilaian) di Rustify dengan data contoh. [Lihat demonya](/brand/rustify-assess.gif)',
  },
  also: 'Pro juga mencakup [{skills} skill migrasi](#skills) dan [{checks} pemeriksaan keamanan yang berjalan lokal](#security).',
  http: {
    title: 'Apa yang berubah saat kamu mengganti client HTTP?',
    text: [
      'Tanyakan ke Pro apa pengganti Axios di Rust. Pro merekomendasikan Reqwest dan menandai satu perbedaan yang bisa mengubah cara aplikasimu menangani permintaan yang gagal.',
      'Bandingkan respons sebelum dan sesudah perbaikan yang disarankan, lalu jalankan pemeriksaan yang sama di komputermu.',
    ],
    skills: 'Lihat semua {skills} skill',
    study: 'Lihat studi kasus checkout',
  },
  after: {
    title: 'Setelah pembayaran',
    text: 'Ambil license key dari Polar. Atur client MCP di komputermu, lalu coba cari satu package untuk memastikan aksesnya sudah aktif.',
    steps: 'Lihat langkah penyiapan',
    portal: 'Portal pelanggan (bahasa Inggris)',
  },
  help: {
    title: 'Ada pertanyaan tentang Pro?',
    text: 'Rust Anything dibuat oleh [Erkam Yaman](/about). Untuk pertanyaan soal produk atau pembayaran, kirim email ke [hello@rustanything.ai](mailto:hello@rustanything.ai). Jangan sertakan license key.',
  },
}

export const pricing: PricingText = {
  title: 'Harga Rust Anything Pro',
  note: 'Harga dalam USD. Paket bulanan dan tahunan diperpanjang otomatis sampai dibatalkan. Paket 90\u00a0hari cukup sekali bayar.',
  billing: 'Periode tagihan',
  period: { monthly: 'Bulanan', days90: '90 hari', yearly: 'Tahunan' },
  per: { monthly: '/ bulan', days90: '/ 90 hari', yearly: '/ tahun' },
  regular: 'Harga normal',
  christmas: 'Harga Natal',
  withCode: 'Dengan kode',
  once: 'Sekali bayar dengan kartu, Apple Pay, atau Google Pay',
  orOnce: 'Atau sekali bayar {days90} untuk 90\u00a0hari',
  free: {
    name: 'Gratis',
    license: 'Lisensi MIT',
    action: 'Coba CLI (bahasa Inggris)',
    benefits: [
      'Rekam perilaku program aslinya',
      'Bandingkan keluaran dan jalankan gate di komputermu',
      'Server MCP lokal dan skill alur kerja',
      'Tanpa akun',
    ],
  },
  pro: {
    action: {
      monthly: 'Langganan Pro, {launch} per bulan',
      days90: 'Beli Pro 90 hari, {days90}',
      yearly: 'Langganan Pro tahunan, {yearly}',
    },
    newTab: '(terbuka di tab baru)',
    benefits: [
      'Rentang percepatan dan biaya token sebelum kamu memporting Python, JavaScript, atau TypeScript',
      'Semua {skills} skill migrasi',
      '{checks} pemeriksaan keamanan beserta saran perbaikannya',
      'Pencarian crate dan resep porting tanpa batas',
      'Bisa dipakai di Claude Code, Codex, Cursor, dan VS Code',
      'Lisensi untuk satu developer',
    ],
    terms: {
      monthly:
        'Kamu membayar di Polar. Kode diskonnya otomatis berlaku untuk 100 orang pertama yang memakainya. Harganya tetap {launch} per bulan, belum termasuk pajak, selama kamu terus berlangganan. Bisa dibatalkan kapan saja.',
      days90:
        'Bayar {days90} sekali dan pakai Pro selama 90 hari. Itu setara {days90Month} per bulan, belum termasuk pajak. Paket ini tidak diperpanjang otomatis, jadi tidak ada yang perlu dibatalkan.',
      yearly:
        'Ditagih {yearly} per tahun. Dua belas bulan dengan harga normal totalnya {monthlyYear}. Kalau kamu mendapat harga Natal bulanan dan terus berlangganan, totalnya {launchYear} untuk 12 bulan. Semuanya belum termasuk pajak.',
    },
  },
  company: {
    name: 'Company pack',
    once: 'sekali bayar',
    action: 'Lihat isinya (bahasa Inggris)',
    benefits: [
      'Dua port, tidak dihitung per pengguna',
      'Semua {skills} skill sebagai berkas di repositorimu',
      'Dokumen serah terima yang tetap dipegang timmu',
    ],
  },
  team: {
    name: 'Tim',
    seats: '2–25 pengguna',
    per: '/ pengguna / bulan',
    note: 'Key setiap pengguna masih kami buat secara manual. Untuk paket Tim, kirim email dulu.',
    action: 'Minta penawaran lewat email',
    benefits: ['Semua isi Pro untuk setiap developer', 'Satu invoice untuk seluruh tim', 'Dukungan prioritas lewat email'],
  },
  enterprise: {
    name: 'Perusahaan',
    seats: '26+ pengguna',
    note: 'Untuk organisasi besar yang butuh paket khusus.',
    action: 'Hubungi kami',
    benefits: ['Semua isi paket Tim', 'Harga sesuai jumlah developer', 'Pengguna bisa dipindahkan antartim dengan fleksibel'],
  },
  maintainers: 'Kamu mengelola proyek sumber terbuka? Kamu mungkin memenuhi syarat untuk 12 bulan Pro tanpa biaya.',
  eligibility: 'Cek syaratnya',
  subscribed: 'Sudah punya key?',
  setup: 'Siapkan Pro',
  pay: {
    every: 'Semua paket Pro menerima',
    also: '',
    names: {
      visa: 'Visa',
      mastercard: 'Mastercard',
      amex: 'American Express',
      discover: 'Discover',
      'apple-pay': 'Apple Pay',
      'google-pay': 'Google Pay',
      'wechat-pay': 'WeChat Pay',
      alipay: 'Alipay',
    },
    note: 'Apple Pay dan Google Pay muncul kalau perangkat dan browsermu mendukungnya.',
    how: {
      title: 'Cara membeli',
      steps: [
        'Pilih paket, lalu klik tombol oranye di atas. Halaman pembayarannya berbahasa Inggris.',
        'Isi kolom Email, lalu pilih negaramu di Billing address (alamat penagihan).',
        'Pilih kartu, Apple Pay, atau Google Pay, lalu klik Subscribe now (paket bulanan dan tahunan) atau Pay now (paket 90\u00a0hari).',
        'Salin license key yang muncul setelah pembayaran, lalu ikuti [langkah penyiapan](/pro/setup) untuk menghubungkan agenmu.',
      ],
    },
  },
}

export const budget: typeof BUDGET_TEXT = {
  title: 'Cukupkah satu fungsi untuk mencapai targetmu?',
  intro: 'Pakai hasil profiling dari eksekusi yang biasa kamu jalankan, atau coba contohnya. Perhitungannya hanya berjalan di browsermu.',
  share: 'Waktu di satu fungsi',
  goal: 'Target percepatan untuk seluruh eksekusi',
  aim: ['Targetkan', 'untuk fungsi ini.'],
  tooSmall: 'Satu fungsi tidak akan cukup.',
  why: 'Dalam eksekusi 100 ms, fungsi ini harus turun dari {share}\u00a0ms menjadi sekitar {budget}\u00a0ms. Lakukan benchmark dulu sebelum memporting kode lainnya.',
  whyNot:
    'Bagian lain dari program sudah memakan {rest} ms dari setiap 100 ms, sama dengan atau melebihi seluruh jatah {total} ms. Lakukan profiling dulu pada bagian yang lebih besar.',
  assumes: 'Perhitungan ini menganggap waktu bagian lain tidak berubah dan panggilan ke Rust tidak menambah waktu.',
  reach: 'Bisakah sebuah port mencapai {target}×? Pro memberimu rentang yang realistis dan biaya tokennya.',
  plans: 'Lihat Pro, mulai {launch} per bulan',
  compare: 'Bandingkan estimasi gratis dan Pro →',
  measure: 'Ukur dengan CLI gratis (bahasa Inggris) →',
  copy: 'Salin catatan tinjauan',
  copied: 'Catatan tinjauan tersalin',
  manual: 'Catatan tinjauan untuk disalin manual',
  brief: {
    title: 'Tinjauan migrasi ke Rust · hanya skenario',
    scenario: 'Satu fungsi memakai {share}% waktu eksekusi. Target untuk seluruh eksekusi adalah {goal}×.',
    assumes: 'Menganggap waktu bagian lain tidak berubah dan panggilan fungsi tidak menambah waktu.',
    possible:
      'Lakukan benchmark fungsi ini dengan target percepatan {target}×. Sebelum rilis, ukur lagi seluruh workload dan bandingkan keluarannya.',
    impossible: 'Fungsi ini saja tidak bisa mencapai target. Lakukan profiling pada bagian yang lebih besar sebelum memporting.',
    stop: 'Berhenti kalau perilakunya berubah atau seluruh workload meleset dari target.',
  },
}

export const sampleText: typeof SAMPLE_TEXT = {
  title: 'Pengukuran yang sama, gratis dan dengan Pro',
  question: 'Pertanyaan',
  free: 'CLI gratis',
  answered: 'Jawaban tanggal {date}.',
  guide: 'Cara memperkirakan biaya dan percepatan (bahasa Inggris)',
  plans: 'Bandingkan paket Pro',
  target: 'Cek target kecepatanmu gratis',
}

export const sample: Sample = {
  date: '28\u00a0Desember 2026',
  input:
    'Job Python yang berjalan 8.4 detik. Satu fungsi memakan 62% waktu eksekusi dan fungsi kedua 18%. Targetnya seluruh eksekusi berjalan 1.3x lebih cepat.',
  note: 'Angka pengukurannya rekaan. Kolom Pro adalah jawaban asli dari layanannya untuk angka tersebut.',
  rows: [
    ['Kesimpulan', 'Layak ditinjau lebih jauh', 'Layak untuk sebagian kode: port fungsi pertama'],
    ['Seluruh eksekusi, fungsi pertama di Rust', 'Maksimal 2.63x', '1.35x hingga 2.28x'],
    ['Seluruh eksekusi, kedua fungsi di Rust', 'Maksimal 5.00x', '1.51x hingga 3.63x'],
    ['Token agen, fungsi pertama', '0.3 juta hingga 3.9 juta, semua bahasa', '0.37 juta hingga 4.6 juta, berkas Python seukuran ini'],
    ['Biaya token, fungsi pertama', 'Tidak tersedia', '$0.06 hingga $0.54 menurut harga resmi API'],
    ['Port tercatat yang cocok dan berjalan lebih cepat', '21 dari 32, semua bahasa', '10 dari 12 untuk Python'],
    ['Kapan berhenti', 'Kamu tentukan sendiri', '4.6 juta token, atau lebih dari 20% tidak cocok setelah putaran kedua'],
  ],
  limit:
    'Pro tidak memperkirakan biaya token untuk fungsi kedua karena berkasnya lebih kecil dari semua berkas yang tercatat. Di TypeScript, angka yang sama menghasilkan 0.51x hingga 1.41x untuk fungsi pertama. Port-nya bahkan bisa lebih lambat dari aslinya, jadi Pro menyarankan untuk memporting satu fungsi dan mengukurnya dulu.',
}

export const lookup: typeof LOOKUP_TEXT = {
  run: 'Eksekusi MCP lokal · 18 Des 2026',
  intro:
    'Axios menganggap semua respons di luar 2xx sebagai error. Hasil pencarian mengarah ke pemeriksaan di bawah: hanya `status().is_success()` yang cocok dengan Axios pada setiap respons.',
  inspect: 'Lihat hasil pencarian',
  about:
    'Kami menjalankan server Pro secara lokal dengan akun tes. Setiap perbedaan mencantumkan apakah ada hasil pemeriksaan yang mendukungnya (`verified`). Di katalog, entri ini secara keseluruhan ditandai {state}.',
  reviewed: 'sudah ditinjau',
  unreviewed: 'belum ditinjau',
  saved: 'JSON hasil pencarian yang disimpan',
  question: 'Respons mana yang dihitung sebagai error?',
  compared: 'Lewat pemeriksaan terpisah, kami membandingkan Axios {axios} dan Reqwest {reqwest}.',
  match: 'cocok',
  and: ' dan ',
  result: 'Perbaikan yang disarankan masih menerima {remaining}. Kalau yang diperiksa rentang 2xx, hasilnya cocok dengan Axios pada semua {n} respons.',
  details: 'Lihat setiap hasil dan jalankan ulang',
  table: 'Hasil per status HTTP',
  legend:
    'Raw memakai `send()`. Fix menambahkan `error_for_status()`. Kami hanya membandingkan apakah sebuah respons dihitung berhasil atau error. Respons 302 tidak punya header Location. Rantai pengalihan, parsing JSON, dan detail error belum diuji.',
  rerun: 'Kalau kamu sudah meng-clone repositorinya dan punya Rust serta Node.js, pemeriksaan ini bisa kamu jalankan gratis.',
  source: 'Kode sumber tes',
  results: 'JSON hasil',
  axios: 'Dokumentasi error Axios',
  reqwest: 'Dokumentasi Reqwest',
  verifier: 'Lihat verifier gratis menangkap respons yang berubah (bahasa Inggris)',
}

export const checkout: typeof CHECKOUT_TEXT = {
  kind: 'Studi kasus · Layanan checkout',
  title: 'Kesalahan ongkir ketahuan tepat di batas gratis ongkir',
  story: [
    'Dalam simulasi checkout ini, **pesanan mulai $50 gratis ongkir**. Versi Rust-nya memakai `>`, bukan `>=`. Kedua pesanan yang direkam dan 20 perbandingan tambahan lulus karena tidak ada yang tepat mengenai batas itu.',
    'Kami mencantumkan batas itu di skill tinjauan migrasi. Skill tersebut menandai kasus yang belum ada: pesanan tepat $50. Saat pesanan itu diputar ulang dengan CLI gratis, terlihat ongkir $5 yang keliru.',
    'Setelah diperbaiki, ketiga pesanan dan 21 perbandingan tambahan cocok. Saat bug itu dikembalikan, tes barunya gagal.',
  ],
  report: 'Contoh laporan (PDF bahasa Inggris, 3 halaman)',
  run: 'Jalankan dengan CLI gratis (bahasa Inggris)',
  table: 'Ongkir menurut subtotal pesanan',
  scope: 'USD · TypeScript ke Rust',
  head: ['Subtotal', 'Aslinya', 'Port pertama', 'Setelah diperbaiki'],
  free: 'Gratis',
  error: 'Salah',
  note: 'Rust Anything v6.0.0 · Input sintetis. Pemeriksaan ini hanya mencakup perhitungan ongkir.',
}

export const faqText: typeof FAQ_TEXT = {
  title: 'Sebelum membeli',
  maintainers: 'Untuk maintainer proyek sumber terbuka',
  apply: 'Ajukan 12 bulan Pro gratis, bisa diperpanjang selama kamu masih memenuhi syarat. Kamu perlu memenuhi salah satu syarat berikut.',
  needs: [
    'Repositori yang kamu kelola punya minimal 1000 bintang di GitHub',
    '50 ribu unduhan per bulan di npm, PyPI, crates.io, atau registry serupa',
    '10 kontributor dari luar dengan pull request yang sudah di-merge dalam 12 bulan terakhir',
    'Kamu tercantum sebagai maintainer di proyek milik foundation atau proyek bahasa pemrograman',
  ],
  action: 'Ajukan dengan tautan repositorimu',
}

export const questions: typeof PRO_FAQ = [
  {
    q: 'Apa kelebihan Pro dibanding CLI gratis?',
    a: 'CLI gratis mengukur satu eksekusi, merekam aslinya, membandingkan port, dan menjalankan gate. Pro menambahkan [rentang percepatan yang realistis dan biaya token](/pro#worth-it) dari port yang sudah tercatat, [pencarian crate Rust](/pro#lookup) untuk 392 library dan fungsi bawaan JavaScript, Python, Java, Go, PHP, C#, dan Ruby, [skill migrasi](/pro#skills) untuk agenmu, dan [pemeriksaan keamanan yang berjalan lokal](/pro#security).',
  },
  {
    q: 'Perlukah Pro untuk memverifikasi port?',
    a: 'Tidak. CLI gratis sudah merekam perilaku, membandingkan keluaran, dan menjalankan gate. Kamu bisa menambahkan sendiri input tes apa pun. Pro menambahkan alur kerja khusus untuk memeriksa aturan bisnis dan menyiapkan laporan. Kamu tetap perlu meninjau perubahannya dan [memeriksa perilaku akhirnya (bahasa Inggris)](/verify).',
  },
  {
    q: 'Rentang percepatan tersedia untuk bahasa apa saja?',
    a: 'Python dan JavaScript atau TypeScript. Untuk itu Pro butuh data port dari minimal lima fungsi berbeda dalam bahasa tersebut. Datanya belum cukup untuk Go, Ruby, dan Java, jadi untuk ketiganya Pro menjawab “not enough evidence” (bukti belum cukup) dan tidak menebak. [Pengukuran gratis (bahasa Inggris)](/docs/concepts/worth-it) tetap bisa dipakai untuk ketiganya.',
  },
  {
    q: 'Ada uji coba gratis?',
    a: 'Tidak ada. Mulailah dengan `rust-anything worth-it`, yang memang gratis. Kalau hasilnya menyarankan untuk tetap memakai aslinya, kamu tidak butuh Pro.',
  },
  {
    q: 'Apakah Pro bisa dipakai dengan Rustify?',
    a: 'Bisa. Simpan key di halaman Assess (Penilaian) Rustify, lalu klik Score with Pro (Nilai dengan Pro) untuk melihat apakah sebuah proyek layak dipindahkan ke Rust: kesimpulan, rentang percepatan yang realistis, dan biaya token setiap rencana. Nama fungsi dan nama berkas tetap di komputermu. [Lihat cara menyiapkannya](/pro/setup#rustify).',
  },
  {
    q: 'Kalau laporannya lulus, apakah migrasinya sudah selesai?',
    a: 'Hasil lulus hanya mencakup perbandingan yang kamu jalankan. Laporannya memisahkan yang cocok dari perbedaan yang diterima, kasus yang dilewati, dan bukti yang belum ada. Sebelum mengalihkan trafik, tinjau risiko yang tersisa, ukur seberapa sering panggilan masih memakai aslinya, dan [uji rencana rollback (bahasa Inggris)](/docs/guides/rollout).',
  },
  {
    q: 'Apakah Pro mencakup dependency proyek saya?',
    a: 'Indeks di server Pro mencakup 392 library dan fungsi bawaan JavaScript, Python, Java, Go, PHP, C#, dan Ruby. Sebagian package tidak punya padanan langsung di Rust. Kalau keputusanmu bergantung pada satu dependency tertentu, [tanyakan dulu ketersediaannya](mailto:hello@rustanything.ai?subject=Pro%20package%20coverage) sebelum berlangganan.',
  },
  {
    q: 'Data apa yang diterima server Pro?',
    a: 'Client-mu mengirim dua hal: license key untuk autentikasi, dan argumen tool seperti nama package dan kata pencarian. Pendeteksi kasus yang terlewat dan pembuat laporan berjalan lokal. Jangan masukkan rekaman, snapshot basis data, atau license key ke prompt dan kata pencarian. Penyedia agenmu punya kebijakan datanya sendiri. Skill yang diunduh membawa kode referensi lisensi singkat di SKILL.md, tanpa nama atau emailmu. CLI gratis tidak butuh akun dan tidak mengirim apa pun. Lihat [halaman privasi (bahasa Inggris)](/privacy).',
  },
  {
    q: 'Bagaimana cara membayarnya?',
    a: 'Semua paket Pro menerima Visa, Mastercard, American Express, dan Discover. Apple Pay, Google Pay, dan Link (dompet digital Stripe) muncul di Polar kalau perangkat dan browsermu mendukungnya. GoPay, OVO, DANA, QRIS, dan transfer bank tidak bisa dipakai. WeChat Pay dan Alipay hanya ada di paket 90 hari, untuk alamat penagihan di Tiongkok daratan, Hong Kong, atau Makau.',
  },
  {
    q: 'Apa yang terjadi setelah 90 hari?',
    a: 'Tidak ada tagihan lagi dan key-mu berhenti berfungsi. Untuk lanjut, beli 90 hari lagi dan pakai key yang ditampilkan Polar setelah pembayaran, atau pilih paket yang diperpanjang otomatis.',
  },
  {
    q: 'Siapa yang mengurus pembayaran, pajak, dan pembatalan?',
    a: 'Polar menerima pembayaran dan mengirim invoice. Sebelum membayar, periksa paket, pajak, dan total akhirnya di Polar. Paket bulanan dan tahunan diperpanjang otomatis sampai kamu membatalkannya lewat tautan tagihan di tanda terima atau di [portal pelanggan (bahasa Inggris)](https://polar.sh/rust-anything/portal). Aksesmu tetap berlaku sampai akhir periode yang sudah dibayar. Untuk pertanyaan soal pengembalian dana, kirim email kepada kami beserta nomor pesananmu. Lihat [ketentuan (bahasa Inggris)](/terms).',
  },
]

export const setupPage: typeof SETUP_PAGE_TEXT = {
  title: 'Siapkan Rust Anything Pro',
  intro: 'Hubungkan agenmu ke server MCP yang kami host. License key dipakai untuk mengautentikasi permintaan ke Rust Anything Pro.',
  stuck: 'Ada kendala?',
  help: [
    '**Muncul Unauthorized?** Pastikan langganan atau paket 90\u00a0harimu masih aktif dan client bisa membaca key-mu. Aplikasi yang dibuka dari ikon desktop bisa punya environment yang berbeda dari terminalmu.',
    '**Server tidak muncul?** Periksa konfigurasi client, lalu mulai ulang client-nya. Server lokal dari CLI gratis terpisah dari server Pro.',
    'Butuh bantuan? Kirim nama client dan pesan error yang muncul, tanpa key, ke [hello@rustanything.ai](mailto:hello@rustanything.ai).',
    '[Kembali ke Pro dan harga](/pro)',
  ],
}

export const setup: typeof SETUP_TEXT = {
  key: {
    title: '1. Ambil key dari Polar',
    text: 'Pakai key yang muncul setelah pembayaran, atau buka [portal pelanggan (bahasa Inggris)]({portal}). Jangan sampai key masuk ke chat, tangkapan layar, atau email dukungan. Contoh di bawah hanya berisi referensi ke key, bukan key-nya.',
  },
  client: {
    title: '2. Atur client di komputermu',
    text: 'Pilih client yang kamu pakai. Biarkan referensi variabel di contoh apa adanya.',
    shell: 'Cara mengatur key di Bash atau Zsh',
    shellText:
      'Jalankan ini di terminal yang hanya kamu lihat. Tempel key saat diminta (karakternya tidak akan terlihat), lalu tekan Enter. Buka client dari shell yang sama. Ulangi di setiap sesi shell baru.',
    note: 'Isi {env} dengan key-mu di environment yang menjalankan client, lalu mulai ulang client dari environment itu. Jangan sampai key tersimpan di riwayat shell atau berkas proyek.',
    copy: 'Salin pengaturan {client}',
    clients: [
      {
        where: 'Jalankan di terminal (Bash atau Zsh)',
        note: 'Pertahankan tanda kutip tunggal supaya perintahnya menyimpan referensi variabel, bukan key-nya. Cek /mcp di Claude Code.',
      },
      { where: 'Jalankan di terminal', note: 'Jalankan codex mcp list untuk memastikan servernya sudah aktif.' },
      {
        where: 'Gabungkan ke ~/.cursor/mcp.json',
        note: 'Pertahankan entri mcpServers yang lain. Cek servernya di pengaturan MCP Cursor.',
      },
      {
        where: 'Gabungkan ke ~/.copilot/mcp-config.json di mesin yang menjalankan Copilot',
        note: 'Untuk VS Code dengan GitHub Copilot, atur variabelnya di mesin yang menjalankan Copilot. Kalau COPILOT_HOME sudah diatur, pakai mcp-config.json di folder itu. Pertahankan entri mcpServers yang lain, lalu mulai sesi Copilot baru.',
      },
    ],
  },
  check: {
    title: '3. Coba satu pencarian sungguhan',
    text: 'Minta agenmu menjalankan prompt ini.',
    copy: 'Salin prompt',
    after:
      'Di riwayat tool harus ada panggilan `crate_lookup` yang berhasil ke `{name}`. Jawaban dari model saja belum membuktikan bahwa koneksinya berfungsi.',
  },
  security: {
    title: 'Jalankan pemeriksaan keamanan di komputermu',
    text: 'Mulai dengan [contoh invoice](/pro#security). Bagian keamanan punya tool sendiri dan butuh Python 3.11 atau lebih baru.',
    copy: 'Salin prompt keamanan',
    after: [
      'Unduh setiap path yang tercantum dengan `security_get`, mulai dari offset 0. Ikuti `next_offset` sampai nilainya null. Cocokkan jumlah byte dan SHA-256 setiap berkas dengan manifest, lalu simpan semuanya di satu folder pribadi yang baru.',
      'Baca dulu `GUIDE.md` dan script-nya, lalu jalankan contoh sintetis dari folder itu. Pada port yang rusak, satu penulisan tanpa izin harus ditandai. Port yang sudah diperbaiki harus cocok di kedelapan kasus. Jangan masukkan log, kredensial, dan hasil rekamanmu sendiri ke chat.',
    ],
  },
  skills: {
    title: 'Pasang skill migrasi',
    text: 'Pilih satu tugas dari [katalog skill](/pro#skills). Mulai dengan prompt ini untuk melihat berkas skill tinjauan migrasi.',
    copy: 'Salin prompt skill',
    after: [
      'Sudah memakai [Actionbook Rust Skills](https://github.com/actionbook/rust-skills)? Minta server Pro memanggil `skills_list` dengan `{"rust_skill":"m01-ownership"}` untuk mencari pemeriksaan yang sesuai dengan perbaikan ownership. Coba [verify-ownership](/pro#verify-ownership) untuk melihat apakah dua handle masih berbagi penulisan. Filter ini hanya butuh nama skill.',
      'Minta agenmu mengunduh berkas yang tercantum dengan `skill_get`, mengikuti setiap `next_offset` sampai nilainya null, lalu mencocokkan ukuran dan SHA-256 berkas dengan manifest. Simpan semuanya dalam satu folder di direktori skill pribadimu. Baca petunjuknya sebelum menjalankan script apa pun.',
      'Tinjauan migrasi butuh Rust Anything v6 dan Python 3.11 atau lebih baru. Jalankan di komputermu dan jangan masukkan rekaman mentah ke chat. Kamu bisa mencoba [contoh checkout (bahasa Inggris)](/docs/introduction/quick-start#reproduce-the-checkout-example) dengan data sintetis dulu.',
    ],
  },
  rustify: {
    title: 'Pakai Pro di Rustify',
    text: [
      'Di [Rustify (bahasa Inggris)](/docs/guides/rustify), buka **Assess** (Penilaian, ⌘5), tempel key di kolom **Pro key**, lalu klik **Save key** (Simpan key). Ukur satu workload, lalu klik **Score with Pro** (Nilai dengan Pro) untuk melihat kesimpulan, rentang percepatan yang realistis, dan biaya token setiap rencana.',
      'Rustify menyimpan key di folder pengaturanmu (`~/Library/Application Support/rustify/pro-key` di Mac), dan hanya kamu yang bisa membacanya. **Forget key** (Lupakan key) menghapusnya. Pengukuran dan porting tetap berjalan lokal dan gratis. Key hanya dikirim saat kamu mengeklik **Score with Pro**, bersama ID anonim (u1, d1...), angka, dan nama package publik. **Show what is sent** (Tampilkan yang dikirim) menampilkan permintaan itu lebih dulu.',
      'Kalau di langkah 2 kamu menambahkan server Pro ke konfigurasi level user di Claude Code atau Codex, coding agent yang dijalankan Rustify untuk porting juga bisa memakainya.',
    ],
  },
  button,
}
