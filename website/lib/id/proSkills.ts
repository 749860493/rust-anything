import type { CATALOG_TEXT } from '../../components/pro/SkillCatalog'

export const catalog: typeof CATALOG_TEXT = {
  title: '{n} skill migrasi',
  intro: 'Pilih satu tugas, lalu minta agenmu mengambil skill itu dengan menyebut namanya lewat server MCP Pro.',
  categories: 'Kategori skill',
  install: 'Cara memasang skill',
  runtime:
    'Delapan pemeriksaan pertama di bawah memakai [CLI yang di-build dari kode sumber (bahasa Inggris)](https://github.com/erkamyaman/rust-anything/blob/main/docs/shadow-replay.md).',
  example: 'Contoh tes',
  exampleFor: ' untuk {title}',
  synthetic: 'Contoh sintetis',
  groups: {
    review: 'Rencana dan tinjauan',
    evidence: 'Bukti rilis',
    lifecycle: 'Siklus hidup aplikasi',
    data: 'Layanan dan data',
    interfaces: 'Package dan antarmuka',
    runtime: 'Pesan dan stream',
    recovery: 'Job dan pemulihan',
    files: 'Berkas dan state',
    editors: 'Editor dan input',
    media: 'Ekspor media',
  },
  skills: {
    'worth-it': {
      title: 'Layakkah memakai Rust?',
      description:
        'Ukur satu eksekusi sungguhan, lalu dapatkan kesimpulan, rentang percepatan yang realistis, dan biaya token setiap rencana, berdasarkan port yang sudah tercatat. Hanya ID anonim, angka, dan nama package publik yang keluar dari komputermu.',
    },
    'migration-review': {
      title: 'Rencanakan dan tinjau migrasi',
      description: 'Pilih modul pertama, cari aturan bisnis yang belum tercakup input tes, dan siapkan laporan yang bisa dicetak.',
    },
    'port-pitfalls': {
      title: 'Periksa perilaku pustaka',
      description: 'Temukan perbedaan pembulatan, pengurutan, panjang string, dan keluaran JSON sebelum memilih crate Rust.',
    },
    'verify-ownership': {
      title: 'Periksa handle mana yang melihat perubahannya',
      description:
        'Setelah memperbaiki E0382, E0499, atau E0502 dengan clone atau borrow, periksa handle mana yang berbagi pembaruan dan mana yang menyimpan salinan sendiri.',
      example:
        'Kedua versi Rust berhasil dikompilasi. Menyalin nilainya mengubah tiga pembacaan di tengah, padahal snapshot pertama dan terakhir cocok. Dengan berbagi handle, keenam fase contoh Python cocok semua.',
    },
    'fix-diff-mismatches': {
      title: 'Selidiki kasus yang gagal',
      description:
        'Kelompokkan perbedaan menurut penyebabnya, temukan resep porting yang relevan, dan jalankan ulang kasus yang memperlihatkan masalahnya.',
    },
    'verify-backend-execution': {
      title: 'Periksa backend mana yang berjalan',
      description:
        'Bandingkan panggilan backend dengan apa yang diterima pemanggil. Temukan fallback diam-diam, pekerjaan yang dilewati, dan efek yang hilang di tes yang lulus.',
      example:
        'Sebuah tes shortcut melaporkan sukses. Trace-nya menunjukkan bahwa tes itu sudah selesai sebelum tombolnya didaftarkan, dan listener tidak menerima apa pun.',
    },
    'verify-benchmark-evidence': {
      title: 'Audit hasil benchmark',
      description:
        'Hitung ulang median dari sampel mentah, tandai baseline yang belum ada, dan periksa waktu serta memori terhadap batas absolut dan relatif.',
      example:
        'Lima eksekusi masing-masing memakan 99 ms, tetapi ringkasannya menyebut median 19 ms. Pemeriksa menolak ringkasan itu. Setelah mediannya dibetulkan, pemeriksa menandai bahwa batas 30 ms terlampaui.',
    },
    'verify-port-coverage': {
      title: 'Audit cakupan migrasi',
      description:
        'Hitung ulang persentase penyelesaian dari daftar fitur dan jumlah tes. Lihat pengecualian, tugas yang ditunda, dan tes yang dilewati yang tidak masuk hitungan itu.',
    },
    'verify-upstream-drift': {
      title: 'Tinjau perubahan upstream',
      description:
        'Bandingkan dua rilis Git dan lacak apa yang dilakukan port Rust terhadap setiap perubahan. Tandai path yang belum ditangani serta berkas bukti yang hilang atau berubah.',
    },
    'verify-session-restore': {
      title: 'Pulihkan workspace setelah restart',
      description:
        'Bandingkan jendela yang disimpan dengan workspace yang benar-benar terbuka lagi setelah keluar, menutup jendela, atau membuka aplikasi dengan folder tertentu.',
      example:
        'Kedua proyek tersimpan dengan benar. Setelah keluar, port malah membuka jendela kosong dan gagal di satu dari delapan pemeriksaan pada empat skenario restart.',
      source: 'Pemulihan jendela di VS Code',
    },
    'verify-profile-isolation': {
      title: 'Pastikan profil portable tidak tercampur',
      description:
        'Periksa instalasi mana yang membaca dan menulis pengaturan serta state ekstensi saat salinan portable dan path profil eksplisit berebut prioritas.',
      example:
        'Kedelapan snapshot disk terlihat benar. Log aksesnya menunjukkan bahwa salinan kedua sempat membaca pengaturan ekstensi milik salinan pertama.',
      source: 'Mode portable VS Code',
    },
    'verify-idle-work': {
      title: 'Deteksi pemindaian direktori saat idle',
      description:
        'Bandingkan pembacaan direktori saat idle di proyek kecil dan besar. Pastikan cache yang diam tetap merespons perubahan.',
      example:
        'Dalam lima tick idle, pemindaian ulang penuh di setiap tick menghasilkan 20 pembacaan untuk empat direktori dan 320 untuk 64 direktori. Versi dengan cache tidak membaca sama sekali saat idle dan tetap menemukan perubahan berikutnya saat di-refresh.',
      source: 'Interval polling file watcher Rust',
    },
    'verify-child-processes': {
      title: 'Periksa pembersihan proses anak',
      description:
        'Periksa trace proses untuk mencari console yang muncul sekejap, proses yang terlambat keluar, dan proses pembantu yang masih berjalan setelah sukses, gagal, atau dibatalkan.',
      example:
        'Ketiga tugas mengembalikan balasan yang diharapkan. Satu tugas memunculkan console sekejap dan satu lagi meninggalkan proses pembantu yang masih berjalan 200 ms setelah dibatalkan. Hanya satu yang lulus.',
      source: 'Perilaku proses anak di Node.js',
    },
    'port-web-server': {
      title: 'Pindahkan layanan HTTP',
      description: 'Port rutenya satu per satu, lalu periksa kode status, header, parameter query, dan respons error.',
    },
    'port-partial-updates': {
      title: 'Verifikasi pembaruan sebagian',
      description:
        'Baca data yang tersimpan setelah permintaan PATCH. Periksa apa yang terjadi saat sebuah field tidak dikirim, dikosongkan, atau diisi false.',
      example:
        'Delapan respons simulasi mengembalikan 204 di kedua sisi, tetapi dua datanya berbeda. Dengan membedakan field yang tidak ada dari null eksplisit, kedelapannya cocok lagi.',
      source: 'Cara Serde mengenali ada tidaknya field',
    },
    'port-database-layer': {
      title: 'Migrasikan akses basis data',
      description: 'Periksa cara Rust menangani null, tipe numerik, urutan baris, dan hasil transaksi.',
    },
    'port-erp-reports': {
      title: 'Cocokkan ekspor invoice',
      description: 'Bandingkan baris demi baris dan format CSV untuk menangkap kesalahan tagihan yang saling menutupi di total akhir.',
    },
    'port-cli': {
      title: 'Pertahankan perilaku CLI',
      description: 'Jaga teks bantuan, exit code, dan aliran keluaran tetap sama untuk script yang bergantung padanya.',
    },
    'verify-native-install': {
      title: 'Periksa package npm yang terpasang',
      description:
        'Periksa dependency platform dan binernya. Kamu juga bisa mencoba memuat package itu untuk melihat backend mana yang dipilihnya.',
      example:
        'Di Mac, dua panggilan tes memberi jawaban yang sama, dengan atau tanpa package platform terpasang. Instalasi kedua ternyata diam-diam memakai JavaScript.',
      source: 'Laporan dependency platform npm',
    },
    'port-python-bindings': {
      title: 'Pertahankan perilaku Python',
      description:
        'Periksa panggilan apa saja yang diterima ekstensi Rust dan apakah perubahan pada list bersama tetap terlihat oleh pemanggil Python.',
      example:
        'Menambahkan satu item mengembalikan None di kedua versi, tetapi hanya versi Python yang menyimpan perubahannya. Mengembalikan list bersama dari Rust memulihkan perilaku yang diharapkan.',
      source: 'Diskusi PyO3 tentang penyalinan',
    },
    'verify-shadow-replay': {
      title: 'Putar ulang dependency live sekali saja',
      description:
        'Periksa setiap permintaan keluar sebelum memberikan balasan rekamannya ke port. Temukan titik pemeriksaan pertama yang mulai berbeda.',
      example:
        'Dua prompt yang identik menghasilkan empat balasan berbeda dalam dua permintaan. Kalau prompt pertama diubah, pemutaran ulang berhenti sebelum prompt itu menerima balasan.',
    },
    'verify-sse-framing': {
      title: 'Periksa server-sent events di setiap titik potong byte',
      description:
        'Potong stream di tengah karakter UTF-8, akhir baris, dan pemisah event. Periksa event yang sampai ke pemanggil.',
      example:
        'Demo ini memotong emoji kepiting menjadi dua pembacaan. Mendekode setiap chunk sendiri-sendiri merusak event-nya, meskipun respons HTTP-nya berhasil.',
    },
    'verify-retry-budget': {
      title: 'Periksa rate limit dan batas retry',
      description: 'Pakai jam virtual untuk membandingkan retry 429 dan 503 dengan tenggat dan batas jumlah percobaan.',
      example: 'Retry-After dua detik menunda percobaan kedua ke 2000 ms. Penundaan lima detik melampaui batas tiga detik.',
    },
    'verify-cancellation': {
      title: 'Deteksi pekerjaan yang terus berjalan setelah dibatalkan',
      description:
        'Hentikan sebelum dikirim, saat backoff, dan saat permintaannya sedang diproses. Hitung task dan penulisan setelah pemanggil pergi.',
      example: 'Respons sukses yang terlambat tiba di 700 ms. Pemanggil yang sudah membatalkan tidak boleh meninggalkan task atau commit.',
    },
    'verify-schema-evolution': {
      title: 'Pertahankan field dari client yang lebih baru',
      description:
        'Kirim field asing, null, dan nilai enum baru bolak-balik melalui relay bertipe. Tolak ID wajib yang formatnya salah.',
      example: 'Relay yang hanya menyalin field yang dikenalnya kehilangan objek bersarang, padahal ID yang dikembalikan tetap benar.',
    },
    'verify-credential-scope': {
      title: 'Cegah kredensial terkirim ke origin lain',
      description:
        'Periksa penanda otorisasi sintetis saat ada pengalihan di origin yang sama, host berubah, nomor port berubah, dan ada client kedua.',
      example: 'Menurut kebijakan ini, pengalihan ke nomor port lain di host yang sama harus menghilangkan penanda client pertama.',
    },
    'verify-stream-memory': {
      title: 'Ukur memori saat stream membesar',
      description:
        'Perbesar stream dari 256 KiB ke 32 MiB. Lacak alokasi puncak, jumlah byte yang dibaca, dan buffer yang belum dilepas.',
      example: 'Contoh ini sengaja menahan setiap chunk 4 KiB. Semua byte bisa terkirim, tetapi batas 256 KiB tetap terlampaui.',
    },
    'verify-http-platforms': {
      title: 'Bandingkan perilaku HTTP di tiga sistem operasi',
      description:
        'Jalankan byte respons yang sama di Linux, macOS, dan Windows. Periksa dekode chunk, body yang terpotong, dan pencarian header.',
      example:
        'Harness menolak body yang dinyatakan empat byte padahal hanya dua yang tiba. Harness juga meminta rekaman terpisah dari ketiga sistem.',
    },
    'port-protobuf-relay': {
      title: 'Pertahankan field Protobuf yang lebih baru',
      description:
        'Kirim pesan yang lebih baru lewat relay yang lebih lama. Periksa apa yang tersisa saat relay meneruskan atau mengubah pesan itu.',
      example:
        'Relay Rust pertama hanya mempertahankan field yang dipilih di 2 dari 8 kasus. Perbaikannya lulus di semua 8 kasus. Hanya 4 keluaran yang cocok persis dengan byte Python. Pesan bertanda tangan bisa memerlukan pemeriksaan byte tersendiri.',
      source: 'Field tak dikenal di Protobuf',
    },
    'verify-message-streams': {
      title: 'Periksa kapan jawaban stream aman disimpan',
      description: 'Bandingkan apa yang muncul di layar, bagaimana stream berakhir, dan pesan mana yang sampai ke penyimpanan.',
      example:
        'Client yang menyimpan di message_stop lulus 6 dari 7 kasus offline. Client itu melewatkan error overload yang datang terlambat. Membaca sampai akhir dengan mock Anthropic Rust SDK lulus di semua 7 kasus.',
      source: 'Anthropic Rust SDK',
    },
    'verify-client-recovery': {
      title: 'Deteksi permintaan halaman ganda dan ID error yang usang',
      description:
        'Jeda permintaan halaman, lanjutkan, dan hitung setiap fetch. Periksa ID error terakhir setelah retry dan cari secret sintetis di data diagnostik.',
      example:
        'Demo offline mengembalikan kelima item secara berurutan, tetapi meminta halaman kedua dua kali. Hasilnya lulus 4 dari 5 kasus. Dengan memakai lagi permintaan yang masih tertunda, kelimanya lulus.',
    },
    'verify-agent-effects': {
      title: 'Deteksi panggilan tool ganda',
      description:
        'Uji argumen yang belum lengkap, pembatalan, dan retry terhadap penerima offline. Hitung jumlah permintaan dan pesanan yang tersimpan.',
      example:
        'Penerima menyimpan pesanan teh, tetapi balasannya hilang. Retry dengan key baru menyimpannya dua kali. Client ini lulus 9 dari 12 kasus. Dengan key yang sama dan penerima yang mewajibkannya, semua 12 lulus.',
    },
    'verify-stream-boundaries': {
      title: 'Periksa teks stream',
      description: 'Potong aliran byte di berbagai posisi untuk menangkap karakter UTF-8 yang rusak dan akhir baris yang terputus.',
      example:
        'Tiga potongan berbeda di dalam satu emoji merusak teksnya. Menahan byte yang belum lengkap sampai pembacaan berikutnya memperbaiki ketiganya. Reader yang sudah diperbaiki lulus di semua 17 cara kami memotong atau mengirim input.',
      source: 'Laporan streaming GitHub Actions',
    },
    'port-async-writes': {
      title: 'Lanjutkan penulisan yang terputus',
      description:
        'Hentikan penulisan Tokio di setiap batas byte, lalu periksa apakah ada byte yang hilang atau ganda di stream yang sama.',
      example:
        'Kami menghentikan penulisan lima byte di masing-masing dari empat posisi. Mengulang dari awal selalu menggandakan byte. Dengan hanya mengirim byte yang tersisa, keempatnya lulus.',
      source: 'Perilaku pembatalan Tokio',
    },
    'verify-json-ids': {
      title: 'Cegah ID besar di JSON bertabrakan',
      description:
        'Ikuti ID dari respons Rust sampai di-parse JavaScript. Periksa apakah ada digit yang hilang, tipe yang berubah, atau ID yang bertabrakan.',
      example:
        'Rust mengirim tiga bilangan bulat berurutan mulai dari 9,007,199,254,740,991. JavaScript hanya membaca dua nilai yang berbeda. Setelah kedua sisi sepakat memakai string desimal, ketiga ID tetap utuh.',
      source: 'Safe integer di JavaScript',
    },
    'verify-job-retries': {
      title: 'Deteksi job yang mengirim atau menulis dua kali',
      description:
        'Putar ulang job yang terputus di lingkungan uji. Periksa dampak retry pada penerimanya, bahkan saat job selesai dengan sukses.',
      example:
        'Delapan job selesai dengan sukses, tetapi layanan notifikasi simulasi mencatat sepuluh pengiriman. Dengan satu key tetap untuk setiap job, layanan itu bisa membuang dua duplikatnya.',
      source: 'Panduan retry BullMQ',
    },
    'verify-kafka-recovery': {
      title: 'Periksa apakah restart Kafka aman',
      description:
        'Bandingkan offset yang sudah di-commit dengan pekerjaan yang selesai di setiap partition. Temukan pesan yang bisa terlewat oleh consumer setelah crash.',
      example:
        'Pesan 11 selesai sebelum pesan 10. Kalau offset 12 di-commit saat itu, pesan 10 akan terlewat saat restart. Menunggu sampai kedua penulisan tersimpan permanen menutup celah itu di trace.',
      source: 'Commit consumer Kafka di Rust',
    },
    'port-daily-schedules': {
      title: 'Pastikan job harian mengikuti waktu lokal',
      description:
        'Bandingkan jadwal eksekusi setahun penuh, termasuk tanggal saat satu jam lokal muncul dua kali atau hilang.',
      example:
        'Di simulasi 2026 kami, job pukul 9 pagi waktu New York meleset satu jam pada dua tanggal. Dengan hari kalender, bukan interval 24 jam, semua 365 tanggal cocok.',
      source: 'Perhitungan kalender Chrono',
    },
    'verify-file-identity': {
      title: 'Cegah cache mencampur dua berkas',
      description:
        'Putar ulang rekaman pembukaan berkas dan pembaruan watcher. Periksa apakah cache mematuhi aturan volume soal huruf besar dan kecil di path.',
      example: 'Lib.rs dan lib.rs berisi teks yang berbeda. Berkas mana pun yang dibuka lebih dulu, cache menyajikan isinya untuk kedua nama.',
    },
    'verify-save-outcomes': {
      title: 'Lindungi suntingan saat berkas sedang disimpan',
      description:
        'Periksa balasan proses simpan, tanda belum tersimpan, dan isi byte saat berkas dibuka lagi ketika pengguna terus mengetik selama penulisan asinkron.',
      example:
        'Proses simpan yang lebih lama menandai suntingan yang lebih baru sebagai tersimpan. Bahkan setelah disimpan sekali lagi, berkas yang dibuka kembali masih menampilkan teks lama. Perbaikannya lulus di semua 22 titik pemeriksaan.',
    },
    'verify-state-upgrades': {
      title: 'Pulihkan upgrade yang terputus',
      description:
        'Periksa apakah draf dan pengaturan bertahan saat ID berubah di dua penyimpanan, termasuk saat penulisan baru sebagian, ada konflik, atau terjadi restart.',
      example:
        'Upgrade yang terputus menghapus draf lama sebelum salinan barunya selesai. Tes pemulihan memeriksa kedua data setelah terputus, setelah retry, dan setelah dijalankan sekali lagi.',
    },
    'verify-editor-behavior': {
      title: 'Bandingkan rekaman aksi editor',
      description:
        'Putar ulang trace dari kedua editor secara offline. Tandai suntingan yang berbeda, timeout, dan hasil kosong padahal provider seharusnya mengembalikan data.',
      example:
        'Kedua editor melaporkan bahwa pengeditan dan penyimpanan berhasil. Untuk seleksi yang sama, satu editor mengganti emoji dengan X, sedangkan yang lain mempertahankan emoji dan menambahkan X setelahnya.',
    },
    'verify-extension-contracts': {
      title: 'Bandingkan ekstensi bawaan',
      description:
        'Sebelum menguji perilaku nyatanya, periksa manifest di dalam paket aplikasi untuk mencari ekstensi yang hilang serta perintah, shortcut platform, dan pengaturan default yang berubah.',
      example:
        'Kedua build mendeklarasikan perintah yang sama. Syarat untuk mengaktifkannya dan menampilkannya di command palette ternyata berubah.',
      source: 'Deklarasi perintah VS Code',
    },
    'verify-command-routing': {
      title: 'Ikuti satu ketukan tombol melewati plugin',
      description:
        'Lacak fokus, override perintah, dan penerusan ke handler default. Temukan suntingan yang hilang atau ganda dan handler yang tetap aktif setelah dilepas.',
      example:
        'Isi akhir semua kolom teks sesuai harapan. Satu dari sembilan langkah memperlihatkan handler yang sudah dilepas tetapi masih menerima input.',
    },
    'verify-stale-results': {
      title: 'Deteksi hasil pencarian yang usang',
      description:
        'Periksa setiap pembaruan saat permintaan asinkron selesai tidak berurutan. Temukan hasil terlambat, error, dan pembersihan yang memengaruhi permintaan yang lebih baru.',
      example:
        'Kedelapan skenario berakhir di hasil yang benar. Satu listener sempat menerima hasil lama sebelum hasil yang benar datang.',
    },
    'verify-input-units': {
      title: 'Periksa scroll dan zoom',
      description:
        'Bandingkan input roda mouse dan input piksel di berbagai skala layar. Periksa posisi scroll dan tingkat zoom akhir terhadap kebijakan yang dipilih.',
      example:
        'Semua 96 input didekode dengan benar. Menurut kebijakan yang dipilih, 16 posisi scroll dan 16 tingkat zoom masih berbeda.',
    },
    'verify-audio-cuts': {
      title: 'Temukan perbedaan audio di titik potong',
      description: 'Cari frame PCM dan kanal pertama yang berubah setelah seek, trim, atau resample.',
    },
    'verify-frame-reuse': {
      title: 'Periksa frame video dari cache',
      description: 'Bandingkan piksel, transparansi, dan waktu tampil untuk menangkap overlay usang atau hold yang hilang.',
    },
    'verify-keyframe-seeks': {
      title: 'Periksa seek ke keyframe',
      description:
        'Bandingkan indeks seek MP4 atau MOV dengan timestamp packet untuk menemukan keyframe yang hilang atau titik edit yang bergeser.',
    },
    'verify-parallel-exports': {
      title: 'Bandingkan ekspor serial dan paralel',
      description: 'Temukan frame yang hilang, frame yang berulang, dan overlay usang di titik worker menggabungkan keluarannya.',
    },
    'verify-thumbnail-refresh': {
      title: 'Periksa pembaruan thumbnail',
      description: 'Temukan pratinjau dari cache yang muncul lagi setelah gambarnya disembunyikan, disensor, atau dihapus.',
    },
    'verify-track-selection': {
      title: 'Periksa track yang dipilih',
      description: 'Pastikan decoder mana yang berjalan dan berkas mana yang diekspor saat pengguna tidak mencentang sebuah track.',
    },
  },
}
