import type { SECURITY_TEXT } from '../../components/pro/SecurityChecks'

export const security: typeof SECURITY_TEXT = {
  title: '{n} perbaikan keamanan yang bisa kamu verifikasi sendiri',
  setup: 'Siapkan pemeriksaan keamanan',
  intro:
    'Termasuk dalam paket Pro, Tim, dan Perusahaan. Jalankan satu pemeriksaan di komputermu dengan Python 3.11 atau lebih baru, terapkan perbaikan yang disarankan di kodemu, lalu jalankan lagi pemeriksaannya.',
  choose: 'Pilih contoh keamanan',
  names: {
    'access-policy': 'Kontrol akses',
    'session-revocation': 'Sesi kedaluwarsa',
    'cookie-policy': 'Kebijakan cookie',
    'origin-policy': 'Akses lintas origin',
    'cache-isolation': 'Isolasi cache',
    'data-erasure': 'Penghapusan data',
    'event-replay': 'Proteksi replay',
    'rate-limits': 'Rate limit',
    'log-redaction': 'Data rahasia di log',
    'audit-trail': 'Audit log',
    'release-integrity': 'Integritas rilis',
  },
  examples: {
    'access-policy': {
      title: 'Perubahannya ditolak. Invoice tetap berubah.',
      description:
        'Seorang pengguna dari tim lain mencoba mengedit invoice yang bersifat privat. Kedua layanan menolak permintaan itu, tetapi hanya port yang mencatat satu penulisan.',
      rows: [
        ['Keputusan', 'Ditolak', 'Ditolak', 'Ditolak'],
        ['Perubahan tersimpan', '0', '1', '0'],
      ],
      fix: 'Periksa akses ke invoice sebelum menyimpan apa pun. Ulangi pengeditan yang ditolak dan pastikan basis data tidak mencatat perubahan sama sekali.',
      scope: '8 kasus per build untuk pemilik, rekan satu tim, orang luar, dan pengguna anonim.',
    },
    'session-revocation': {
      title: 'Masih bisa membaca sekali lagi setelah sesi kedaluwarsa.',
      description:
        'Port masih mengizinkan sebuah sesi membaca tepat saat batas idle-nya tercapai. Sesi lain masih bisa mengedit saat pemiliknya kehilangan izin. Satu tick kemudian, kedua kesalahan itu tidak terlihat lagi.',
      rows: [
        ['Baca saat kedaluwarsa', 'Ditolak', 'Diizinkan', 'Ditolak'],
        ['Edit saat izin diturunkan', 'Ditolak', 'Diizinkan', 'Ditolak'],
        ['Satu tick kemudian', 'Ditolak', 'Ditolak', 'Ditolak'],
      ],
      fix: 'Tolak sesi begitu batas waktunya tiba, termasuk tepat di tick kedaluwarsanya. Saat sebuah peran berubah, perbarui izin di semua sesi yang aktif.',
      scope: '90 keputusan per build, mencakup logout, pembatalan sesi, kedaluwarsa, dan perubahan peran.',
    },
    'event-replay': {
      title: 'Satu event, dua commit.',
      description:
        'Setelah restart, sebuah handler menerima event yang sama lagi. Handler itu menyebutnya duplikat, tetapi tetap menyimpan perubahan kedua. Jurnal di sisi penerima memperlihatkannya.',
      rows: [
        ['Balasan kedua', 'Duplikat', 'Duplikat', 'Duplikat'],
        ['Total commit untuk event ini', '1', '2', '1'],
      ],
      fix: 'Simpan tenant dan ID event bersama perubahannya dalam satu transaksi. Terapkan batasan unik supaya pengiriman yang bersamaan hanya bisa commit sekali.',
      scope: '7 pengiriman per build, termasuk satu restart, data yang bertentangan, dan permintaan yang tumpang tindih.',
    },
    'log-redaction': {
      title: 'Catatan privat muncul di log.',
      description:
        'Sebuah catatan sintetis tidak muncul di terminal, tetapi ada di log terstruktur. Pemeriksanya melaporkan nama field dan tujuannya tanpa mencetak isi catatan itu.',
      rows: [
        ['stdout', 'Tak ada', 'Tak ada', 'Tak ada'],
        ['stderr', 'Tak ada', 'Tak ada', 'Tak ada'],
        ['Log terstruktur', 'Tak ada', 'Ada', 'Tak ada'],
      ],
      fix: 'Tulis ke log hanya field yang disetujui, baik saat berhasil maupun saat error. Keluarkan isi catatan dari event terstruktur sebelum ditulis ke log.',
      scope: '3 aliran keluaran per build, diperiksa apakah memuat penanda sintetis secara utuh.',
    },
    'cookie-policy': {
      title: 'Sudah logout, cookie aslinya masih ada.',
      description:
        'Saat logout, port menghapus cookie di path yang berbeda. HttpOnly juga hilang saat cookie diperbarui. Kalau yang diperiksa hanya saat login, kedua perubahan itu terlewat.',
      rows: [
        ['HttpOnly saat diperbarui', 'Ya', 'Tidak', 'Ya'],
        ['Masih ada setelah logout', 'Tidak', 'Ya', 'Tidak'],
      ],
      fix: 'Pertahankan HttpOnly di setiap pembaruan. Hapus cookie dengan nama, path, dan domain yang sama seperti saat cookie dibuat.',
      scope: '4 titik pemeriksaan per build, dari penerbitan awal hingga pembaruan, logout, dan timeout.',
    },
    'origin-policy': {
      title: 'Daftar situs yang diizinkan jadi lebih luas.',
      description:
        'Port mengizinkan credentials untuk origin yang tidak terkait. Di rute yang disetujui, port juga menghilangkan header Vary, padahal header itu memberi tahu cache untuk membedakan origin.',
      rows: [
        ['Origin tidak terkait', 'Ditolak', 'Diizinkan', 'Ditolak'],
        ['Vary menurut origin', 'Ya', 'Tidak', 'Ya'],
      ],
      fix: 'Izinkan credentials hanya untuk origin yang disetujui. Sertakan Vary: Origin kalau responsnya bergantung pada origin yang meminta.',
      scope: '10 snapshot respons per build. Uji perilaku browser secara terpisah.',
    },
    'cache-isolation': {
      title: 'Akun A melihat data cache milik akun B.',
      description:
        'Setelah kedua akun memuat rute yang sama, A membukanya lagi. Semua versi melaporkan cache hit. Hanya port yang mengembalikan penanda privat milik B.',
      rows: [
        ['Hasil cache', 'Hit', 'Hit', 'Hit'],
        ['Data yang dilihat A', 'A', 'B', 'A'],
      ],
      fix: 'Sertakan akun dan tenant di cache key. Periksa siapa pemilik datanya sebelum menyajikannya dari cache.',
      scope: '6 permintaan per build, dengan dua akun yang login dan satu tamu.',
    },
    'data-erasure': {
      title: 'Data yang sudah dihapus muncul lagi setelah restart.',
      description:
        'Saat tenggatnya tiba, data itu sudah hilang dari pencarian dan penyimpanan. Restart memulihkan salinan dari cache. Data lain yang terpisah tetap terlihat dari awal sampai akhir.',
      rows: [
        ['Saat tenggat', 'Tak ada', 'Tak ada', 'Tak ada'],
        ['Setelah restart', 'Tak ada', 'Ada', 'Tak ada'],
      ],
      fix: 'Hapus salinan di cache dan jangan sertakan data yang sudah dihapus saat membangun ulang cache. Lakukan restart, lalu periksa kedua data itu lagi.',
      scope: '12 pengamatan per build di penyimpanan, pencarian, dan cache. Salinan lain tidak termasuk dalam pemeriksaan ini.',
    },
    'rate-limits': {
      title: 'Permintaannya dibatasi. Job tetap berjalan.',
      description:
        'Kuotanya mengizinkan dua job per akun setiap detik. Satu milidetik sebelum window berikutnya, port melaporkan bahwa batasnya tercapai tetapi tetap memulai job.',
      rows: [
        ['Balasan di 999 ms', 'Dibatasi', 'Dibatasi', 'Dibatasi'],
        ['Job yang dimulai permintaan ini', '0', '1', '0'],
        ['Job dari semua permintaan', '5', '6', '5'],
      ],
      fix: 'Reservasi kuota secara atomik sebelum memulai job. Kalau ditolak, berhenti, lalu periksa jurnal worker di batas window.',
      scope: '8 percobaan per build, mencakup permintaan bersamaan, akun yang berbeda, dan tepat di batas window.',
    },
    'audit-trail': {
      title: 'Pengeditan yang ditolak hilang dari audit log.',
      description:
        'Seorang pengguna yang hanya boleh membaca mencoba mengubah invoice. Awalnya penolakan itu ada di audit log. Setelah restart, hanya port yang kehilangan entri tersebut.',
      rows: [
        ['Entri sebelum restart', '4', '4', '4'],
        ['Entri setelah restart', '4', '3', '4'],
      ],
      fix: 'Simpan penolakan secara permanen sebelum melaporkannya sebagai tercatat. Restart layanannya, lalu verifikasi pelaku, keputusan, dan catatan dari keempat tindakan.',
      scope: '4 tindakan per build, mencakup perubahan yang disetujui dan yang ditolak, dengan catatan penulisan yang terpisah.',
    },
    'release-integrity': {
      title: 'Ukuran berkasnya sama, rilisnya salah.',
      description:
        'Package dari rilis sebelumnya terselip ke build Intel. Ukurannya cocok, tetapi SHA-256-nya berbeda dari rencana rilis yang disetujui secara terpisah.',
      rows: [
        ['Ukuran berkas Intel', '32 B', '32 B', '32 B'],
        ['Digest cocok', 'Ya', 'Tidak', 'Ya'],
      ],
      fix: 'Ganti package lama dengan build Intel yang disetujui. Periksa lagi kedua berkas terhadap rencana rilis yang sudah dipastikan keasliannya secara terpisah.',
      scope: '2 berkas package sintetis. Verifikasi rencana rilis dan identitas penanda tangan secara terpisah.',
    },
  },
  synthetic: 'Contoh sintetis',
  observation: 'Pengamatan',
  headers: ['Aslinya', 'Port', 'Diperbaiki'],
  releaseHeaders: ['Disetujui', 'Package', 'Diperbaiki'],
  fix: 'Cara memperbaikinya',
  prompt: 'Lihat prompt untuk agen',
  copy: 'Salin prompt',
  note: 'Contoh-contoh ini menampilkan hasil yang sudah direkam. Hasil lulus hanya berlaku untuk kasus yang kamu jalankan.',
  button: { copied: 'Tersalin', manual: 'Pilih teksnya, lalu salin secara manual' },
}
