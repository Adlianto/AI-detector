use cek_ai::{analyze_text, analyze_text_with_raw_bytes, build_docx_bytes, compute_sha256_hex, extract_docx_data};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Category {
    HumanFiksi,
    HumanAkademik,
    RawAiFiksi,
    RawAiAkademik,
    StealthAi,
    AdversarialWatermarked,
}

impl Category {
    fn label(&self) -> &'static str {
        match self {
            Category::HumanFiksi => "1. Human — Fiksi Natural",
            Category::HumanAkademik => "2. Human — Akademik Formal",
            Category::RawAiFiksi => "3. Raw AI — Fiksi Standar",
            Category::RawAiAkademik => "4. Raw AI — Akademik Standar",
            Category::StealthAi => "5. Stealth AI (Anti-Deteksi)",
            Category::AdversarialWatermarked => "6. Adversarial / Watermarked",
        }
    }

    fn all() -> [Category; 6] {
        [
            Category::HumanFiksi,
            Category::HumanAkademik,
            Category::RawAiFiksi,
            Category::RawAiAkademik,
            Category::StealthAi,
            Category::AdversarialWatermarked,
        ]
    }
}

struct BenchmarkSample {
    id: &'static str,
    category: Category,
    mode: &'static str,
    expected_ai: bool,
    text: &'static str,
}

fn build_dataset() -> Vec<BenchmarkSample> {
    vec![
        // =========================================================================
        // 1. HUMAN — FIKSI NATURAL (4 sampel, mode: "fiksi", expected_ai: false)
        // =========================================================================
        BenchmarkSample {
            id: "H-FIK-01",
            category: Category::HumanFiksi,
            mode: "fiksi",
            expected_ai: false,
            text: "Hujan baru saja reda waktu kereta terakhir dari Bogor masuk jalur empat. Sepatu kets Dito sudah basah kuyup sejak dari menyeberang rel tadi, kaos kakinya berbunyi kecipak tiap kali dia melangkah. Di bangku peron yang cat besinya mulai mengelupas, Naya lagi sibuk mengaduk kopi gelas plastik pakai sedotan pipih.\n\"Telat lagi?\" tanya Naya tanpa menoleh.\n\"Biasa, sinyal ketahan di Tebet dua puluh menit,\" jawab Dito sambil menjatuhkan ranselnya ke lantai keramik. Bahunya pegal bukan main.\nNaya menyodorkan sebungkus roti cokelat yang sudah agak penyet dari dalam tas kanvasnya. \"Makan dulu. Dari siang belum kemasukan nasi, kan?\"\nDito cuma nyengir tipis, merobek plastik pembungkusnya dengan gigi. Lampu neon stasiun berkedip dua kali, memantulkan bayangan kuning pucat di genangan air ujung peron. Petugas keamanan lewat sambil membunyikan peluit pendek, menyuruh penumpang tersisa segera keluar gerbang barat sebelum pukul sebelas malam.",
        },
        BenchmarkSample {
            id: "H-FIK-02",
            category: Category::HumanFiksi,
            mode: "fiksi",
            expected_ai: false,
            text: "Sejak kematian kakek tiga musim kemarau silam, lemari jati di kamar tengah tidak pernah lagi dibuka siapa pun. Kuncinya digantung Ibu pada paku kecil di balik kalender dinding bergambar masjid tua di Kudus. Suatu sore ketika listrik padam seluruh kampung, aku nekat meraih kunci kuningan dingin tersebut. Engselnya menjerit pelan. Bau kapur barus bercampur tembakau cengkeh langsung menyeruak keluar, pekat dan agak apek, mengingatkan aku pada lipatan sarung kakek saban pulang salat Jumat. Di rak paling bawah, tertindih tumpukan kuitansi pajak bumi dan bangunan tahun sembilan puluhan, terselip sebuah buku tulis bersampul karton biru pudar. Tulisan tangannya miring ke kanan, tinta hitamnya sebagian luntur dimakan lembap. Hanya ada tiga baris kalimat pendek di halaman pertama, bertanggal dua hari sebelum kapal barang milik paman dikabarkan hilang di perairan Masalembo.",
        },
        BenchmarkSample {
            id: "H-FIK-03",
            category: Category::HumanFiksi,
            mode: "fiksi",
            expected_ai: false,
            text: "\"Jangan taruh jaring di dekat baling-baling, Man!\" bentak Wak Soleh dari buritan perahu. Angin tenggara bertiup kencang sore itu, membuat suara seraknya nyaris tertelan deru mesin diesel satu silinder yang batuk-batuk.\nArman buru-buru menarik gulungan nilon hijau yang hampir tersangkut kemudi. Tangannya lecet terkena gesekan pemberat timah. \"Tali pengikatnya putus satu, Wak!\"\n\"Ikat pakai tambang cadangan di kolong papan!\" Wak Soleh menunjuk ke dekat ember umpan dengan dagu. Matanya tetap terpaku ke garis awan kelabu rendah di sebelah timur pulau kecil. Kalau awan macam begitu sudah turun menggantung rendah sebelum magrib, alamat gelombang bakal naik cepat. Mereka cuma punya waktu paling lama setengah jam buat mengangkat sisa bubu rajungan sebelum gelap benar-benar menutup alur muara.",
        },
        BenchmarkSample {
            id: "H-FIK-04",
            category: Category::HumanFiksi,
            mode: "fiksi",
            expected_ai: false,
            text: "Ruang sekretariat himpunan jam dua pagi baunya selalu sama: campuran mi instan rebus, kertas fotokopian hangat, sama obat nyamuk bakar yang abunya jatuh ke karpet tipis. Raka telentang di atas tumpukan spanduk bekas kepanitiaan tahun lalu, matanya merem melek menatap kipas angin plafon yang putarannya miring sebelah.\n\"Proposal sponsor tinggal tanda tangan Wakil Dekan besok pagi,\" gumam Tari sambil menutup laptopnya keras-keras. Jarinya kaku setelah empat jam merapikan tabel anggaran yang selisih tiga belas ribu rupiah.\n\"Jam delapan beliau sudah di kampus?\" Raka bangkit duduk sambil mengucek muka.\n\"Setengah delapan malah. Makanya jangan kesiangan lagi. Sekali lagi lu bangun jam sepuluh, gue coret nama lu dari daftar panitia inti.\" Tari meraih jaket parasitnya di sandaran kursi plastik lalu mematikan lampu utama, menyisakan cahaya monitor tua di pojok ruangan.",
        },

        // =========================================================================
        // 2. HUMAN — AKADEMIK FORMAL (4 sampel, mode: "akademik", expected_ai: false)
        // =========================================================================
        BenchmarkSample {
            id: "H-AKA-01",
            category: Category::HumanAkademik,
            mode: "akademik",
            expected_ai: false,
            text: "Pengujian kinerja layanan mikro dilakukan pada lingkungan klaster Kubernetes tiga simpul dengan beban konkuren bertahap mulai dari 100 hingga 2.500 permintaan per detik. Berdasarkan hasil perekaman menggunakan Prometheus sebagaimana mengikuti rancangan uji Pratama dkk. (2023, hlm. 114), rata-rata waktu respons kueri baca pada PostgreSQL meningkat dari 14,2 ms menjadi 187,6 ms ketika jumlah koneksi aktif melampaui batas kolam koneksi bawaan sebesar 100 utas. Penurunan performa paling tajam tercatat pada titik akhir agregasi transaksi bulanan akibat ketiadaan indeks komposit pada kolom tanggal dan kode cabang. Oleh karena itu, penambahan indeks B-tree parsial serta penerapan penyangga Redis dengan waktu kedaluwarsa 60 detik diusulkan guna menekan beban baca langsung ke basis data utama. Evaluasi ulang pascaoptimasi memperlihatkan penurunan latensi persentil ke-95 sebesar 68,4 persen tanpa mengorbankan konsistensi data akhir.",
        },
        BenchmarkSample {
            id: "H-AKA-02",
            category: Category::HumanAkademik,
            mode: "akademik",
            expected_ai: false,
            text: "Penelitian observasional ini menggunakan desain potong lintang untuk menilai hubungan antara pola konsumsi tablet tambah darah dan kejadian anemia pada siswi kelas XI di tiga SMA negeri wilayah Kabupaten Sleman selama periode Maret hingga Mei 2024. Sebanyak 216 responden dipilih melalui teknik pengambilan sampel acak proporsional bertingkat. Kadar hemoglobin diukur menggunakan alat fotometer portabel HemoCue Hb 201+ oleh tenaga analis kesehatan terlatih. Hasil analisis bivariat dengan uji chi-square menunjukkan proporsi anemia (Hb < 12,0 g/dL) mencapai 31,5 persen pada kelompok siswi yang tidak patuh mengonsumsi suplemen mingguan, jauh lebih tinggi dibandingkan kelompok patuh sebesar 11,8 persen (p = 0,002; PR = 2,67). Temuan lapangan sebagaimana dilaporkan Rahmawati dan Nugroho (2022) turut mengonfirmasi bahwa keluhan mual serta kurangnya pemantauan guru usaha kesehatan sekolah menjadi hambatan utama kepatuhan siswi.",
        },
        BenchmarkSample {
            id: "H-AKA-03",
            category: Category::HumanAkademik,
            mode: "akademik",
            expected_ai: false,
            text: "Studi ini menganalisis pengaruh perubahan suku bunga acuan Bank Indonesia (BI-Rate), nilai tukar rupiah terhadap dolar Amerika Serikat, serta rasio kredit bermasalah (NPL) terhadap profitabilitas perbankan yang diproksikan melalui Return on Assets (ROA) pada 28 bank umum konvensional yang terdaftar di Bursa Efek Indonesia periode 2019–2023. Estimasi regresi data panel dengan pendekatan Fixed Effect Model dipilih setelah pengujian Chow dan uji Hausman menghasilkan nilai probabilitas di bawah taraf signifikansi lima persen. Hasil pengolahan data sekunder memperlihatkan bahwa variabel NPL berpengaruh negatif signifikan terhadap ROA dengan koefisien regresi sebesar -0,412, sedangkan kenaikan suku bunga acuan dalam jangka pendek belum langsung menekan margin bunga bersih bank buku empat. Hal ini menunjukkan bahwa struktur dana pihak ketiga yang didominasi tabungan berbiaya murah mampu menahan transmisi kenaikan biaya dana perbankan nasional.",
        },
        BenchmarkSample {
            id: "H-AKA-04",
            category: Category::HumanAkademik,
            mode: "akademik",
            expected_ai: false,
            text: "Berlakunya Undang-Undang Nomor 27 Tahun 2022 tentang Pelindungan Data Pribadi membawa konsekuensi yuridis yang tegas bagi penyelenggara layanan pinjaman daring di Indonesia. Melalui metode penelitian hukum normatif dengan pendekatan perundang-undangan dan studi putusan pengadilan, kajian ini menelaah batas pertanggungjawaban pengendali data atas kebocoran informasi identitas nasabah akibat kelalaian pihak ketiga penyedia komputasi awan. Pasal 35 juncto Pasal 57 undang-undang a quo pada pokoknya mewajibkan pengendali data menerapkan standar pengamanan teknis yang memadai serta menyampaikan pemberitahuan tertulis paling lambat 3 x 24 jam sejak kegagalan pelindungan diketahui. Namun demikian, ketiadaan lembaga pengawas independen yang beroperasi penuh selama masa transisi menyebabkan penegakan sanksi administratif berupa denda maksimal dua persen dari pendapatan tahunan belum berjalan efektif terhadap pelaku usaha tekfin ilegal maupun terdaftar.",
        },

        // =========================================================================
        // 3. RAW AI — FIKSI STANDAR (4 sampel, mode: "fiksi", expected_ai: true)
        // =========================================================================
        BenchmarkSample {
            id: "AI-FIK-01",
            category: Category::RawAiFiksi,
            mode: "fiksi",
            expected_ai: true,
            text: "Kabut tebal menyelimuti hutan pinus ketika Arga melangkahkan kakinya menyusuri jalan setapak yang dipenuhi dedaunan kering. Udara pagi yang dingin menusuk tulang, namun tekad di dalam dadanya tetap menyala untuk menemukan menara tua peninggalan leluhurnya. Setiap hembusan angin membawa bisikan misterius yang membuat suasana di sekelilingnya terasa semakin sunyi dan penuh teka-teki. Di tangannya, sebuah kompas kuningan kuno terus bergetar lembut menunjukkan arah utara menuju puncak bukit terlarang. Selain itu, cahaya matahari yang mulai menembus celah-celah pepohonan memberikan sedikit kehangatan sekaligus harapan baru bagi perjalanannya yang panjang. Setelah berjam-jam mendaki medan yang terjal, akhirnya siluet bangunan batu berlumut tampak berdiri megah di balik tirai kabut. Pada akhirnya, Arga menyadari bahwa perjalanan ini bukan sekadar pencarian harta karun, melainkan perjalanan menemukan jati dirinya yang sejati.",
        },
        BenchmarkSample {
            id: "AI-FIK-02",
            category: Category::RawAiFiksi,
            mode: "fiksi",
            expected_ai: true,
            text: "Di sudut kota Jakarta yang tidak pernah tidur, sebuah kedai kopi mungil bernama Ruang Senja menjadi saksi bisu perjuangan Laras mengejar mimpinya. Setiap pagi, aroma biji kopi panggang yang khas memenuhi seluruh ruangan dan menyambut para pelanggan dengan kehangatan yang menenangkan. Laras selalu meracik setiap cangkir kopi dengan penuh ketelitian karena baginya kopi adalah bahasa universal untuk berbagi cerita. Di sisi lain, tekanan biaya sewa ruko yang terus meningkat sempat membuatnya ragu apakah usaha kecil tersebut mampu bertahan menghadapi persaingan kedai waralaba modern. Namun, senyuman tulus dari para pelanggan setia selalu berhasil mengembalikan semangatnya yang sempat memudar di tengah kelelahan. Seiring berjalannya waktu, konsistensi dan ketulusan hati Laras membuktikan bahwa mimpi yang diperjuangkan dengan kerja keras tidak akan pernah mengkhianati hasil akhirnya.",
        },
        BenchmarkSample {
            id: "AI-FIK-03",
            category: Category::RawAiFiksi,
            mode: "fiksi",
            expected_ai: true,
            text: "Langit jingga di tepi Pantai Parangtritis memantulkan cahaya keemasan di atas permukaan ombak yang bergulung tenang menuju bibir pantai. Senja itu menjadi momen yang sangat berharga bagi Bima dan Citra setelah sepuluh tahun terpisah oleh jarak dan kesibukan masing-masing. Mereka berjalan berdampingan di atas pasir basah sambil mengenang masa kecil yang penuh tawa dan kepolosan tanpa beban. Angin laut yang berhembus lembut seakan ikut menyanyikan lagu kerinduan yang selama ini tersimpan rapat di relung hati keduanya. Meskipun waktu telah mengubah banyak hal dalam kehidupan mereka, ikatan persahabatan yang tulus tetap terasa hangat seperti sedia kala. Pertemuan singkat di bawah langit senja tersebut mengajarkan mereka bahwa sejauh apa pun langkah kaki pergi, kenangan sejati akan selalu menemukan jalan untuk pulang.",
        },
        BenchmarkSample {
            id: "AI-FIK-04",
            category: Category::RawAiFiksi,
            mode: "fiksi",
            expected_ai: true,
            text: "Detektif Hendra berdiri terpaku di depan pintu gudang pelabuhan tua yang sudah puluhan tahun ditinggalkan oleh pemiliknya. Lampu senter di genggamannya menyorot lorong panjang berdebu dengan deretan peti kayu besar yang tersusun rapi namun menyimpan rahasia kelam. Suara tetesan air dari atap seng yang bocor memecah keheningan malam dan menciptakan ketegangan di setiap langkah penyelidikannya. Di atas meja besi yang berkarat, ia menemukan sebuah map merah berisi dokumen transaksi rahasia yang selama ini dicari oleh pihak kepolisian. Tidak hanya itu, jejak sepatu basah di lantai beton menandakan bahwa seseorang baru saja meninggalkan ruangan tersebut beberapa menit sebelum kedatangannya. Dengan penuh kewaspadaan, Hendra segera mengamankan barang bukti penting tersebut sebelum bayangan misterius di balik pintu kembali bergerak mendekat.",
        },

        // =========================================================================
        // 4. RAW AI — AKADEMIK STANDAR (4 sampel, mode: "akademik", expected_ai: true)
        // =========================================================================
        BenchmarkSample {
            id: "AI-AKA-01",
            category: Category::RawAiAkademik,
            mode: "akademik",
            expected_ai: true,
            text: "Perkembangan teknologi kecerdasan buatan telah membawa transformasi yang sangat signifikan terhadap ekosistem pendidikan tinggi di Indonesia dalam beberapa tahun terakhir. Integrasi sistem pembelajaran adaptif memungkinkan perguruan tinggi menyediakan materi perkuliahan yang lebih personal sesuai dengan kebutuhan serta kecepatan belajar masing-masing mahasiswa. Selain itu, pemanfaatan perangkat analitik berbasis algoritma cerdas turut membantu dosen dalam memetakan capaian akademik secara lebih efisien dan terukur. Di sisi lain, adopsi teknologi ini juga menimbulkan berbagai tantangan etis yang berkaitan dengan integritas akademik, ketergantungan teknologi, serta kesenjangan infrastruktur antarwilayah. Oleh karena itu, institusi pendidikan tinggi perlu merumuskan pedoman tata kelola yang komprehensif agar pemanfaatan kecerdasan buatan tetap sejalan dengan tujuan pengembangan berpikir kritis. Secara keseluruhan, kolaborasi antara kesiapan sumber daya manusia dan regulasi yang tepat menjadi kunci utama keberhasilan transformasi pendidikan masa depan.",
        },
        BenchmarkSample {
            id: "AI-AKA-02",
            category: Category::RawAiAkademik,
            mode: "akademik",
            expected_ai: true,
            text: "Transisi menuju pemanfaatan energi terbarukan merupakan langkah strategis yang sangat penting dalam upaya mitigasi perubahan iklim global serta pembangunan ekonomi berkelanjutan. Ketergantungan yang berkepanjangan terhadap bahan bakar fosil terbukti meningkatkan emisi gas rumah kaca yang berdampak langsung pada pemanasan suhu permukaan bumi. Dalam konteks pengembangan kebijakan nasional, optimalisasi potensi tenaga surya, angin, dan panas bumi menawarkan solusi jangka panjang untuk menjaga ketahanan energi secara ramah lingkungan. Selain itu, investasi pada sektor energi hijau berpotensi menciptakan lapangan kerja baru sekaligus mendorong inovasi teknologi bersih di dalam negeri. Namun demikian, keterbatasan pendanaan awal dan kesiapan jaringan distribusi listrik masih menjadi kendala utama yang memerlukan perhatian serius dari pemerintah maupun sektor swasta. Dengan sinergi kebijakan fiskal yang inklusif, percepatan transisi energi bersih dapat terwujud secara efektif dan berkeadilan.",
        },
        BenchmarkSample {
            id: "AI-AKA-03",
            category: Category::RawAiAkademik,
            mode: "akademik",
            expected_ai: true,
            text: "Pesatnya digitalisasi layanan keuangan telah mengubah pola transaksi dan pengelolaan ekonomi masyarakat, khususnya di kalangan generasi muda perkotaan. Kemudahan akses terhadap dompet digital serta layanan pembayaran tunda memberikan fleksibilitas transaksi yang tinggi, tetapi sekaligus meningkatkan risiko perilaku konsumtif apabila tidak diimbangi dengan pemahaman finansial yang memadai. Literasi keuangan digital berperan krusial dalam membekali individu dengan kemampuan mengevaluasi produk keuangan, mengelola anggaran pribadi, serta menghindari jebakan utang konsumtif. Penelitian ini bertujuan mengkaji keterkaitan antara tingkat literasi keuangan digital dan pengendalian diri terhadap keputusan belanja daring mahasiswa. Hasil kajian menunjukkan bahwa individu dengan pemahaman finansial yang baik cenderung memiliki perencanaan keuangan yang lebih rasional dan berorientasi jangka panjang. Edukasi literasi keuangan yang berkelanjutan sangat diperlukan guna membangun ketahanan finansial generasi muda di era ekonomi digital.",
        },
        BenchmarkSample {
            id: "AI-AKA-04",
            category: Category::RawAiAkademik,
            mode: "akademik",
            expected_ai: true,
            text: "Transformasi digital pada sektor perbankan modern menuntut penguatan arsitektur keamanan siber guna melindungi aset finansial serta kerahasiaan informasi nasabah dari ancaman kejahatan daring yang semakin kompleks. Peningkatan volume transaksi elektronik melalui aplikasi perbankan bergerak membuka celah kerentanan baru seperti rekayasa sosial, pencurian kredensial, hingga serangan perangkat lunak perusak. Untuk menghadapi dinamika ancaman tersebut, lembaga perbankan dituntut mengimplementasikan enkripsi berlapis, autentikasi multifaktor, serta pemantauan anomali trafik secara waktu nyata. Kepatuhan terhadap standar keamanan informasi internasional juga menjadi fondasi utama dalam menjaga tingkat kepercayaan publik terhadap stabilitas sistem keuangan digital. Penguatan kapasitas sumber daya manusia di bidang keamanan informasi dan edukasi kesadaran siber bagi nasabah harus berjalan beriringan agar ekosistem perbankan nasional tetap tangguh menghadapi risiko masa depan.",
        },

        // =========================================================================
        // 5. STEALTH AI (ANTI-DETEKSI) (4 sampel, tanpa frasa klise + ritme variatif)
        // =========================================================================
        BenchmarkSample {
            id: "ST-AI-01",
            category: Category::StealthAi,
            mode: "fiksi",
            expected_ai: true,
            text: "Jarum detik itu berhenti lagi. Koh Heng menyipitkan mata di balik kaca pembesar tunggalnya, memperhatikan roda gigi kuningan seukuran biji wijen yang pegas halusnya bengkok sedikit di bagian ujung. Kios sempitnya di lorong belakang Pasar Baru sudah buka sejak pukul sembilan pagi, dikelilingi puluhan jam dinding tua yang berdetak tidak serempak.\nOrang jarang datang membawa arloji mekanik sekarang. Kebanyakan memilih jam pintar berlayar sentuh yang tinggal dibuang saat baterainya mati.\n\"Masih bisa diselamatkan, Koh?\" tanya seorang pemuda berkemeja putih sambil meletakkan arloji perak warisan ayahnya di atas etalase kaca.\nKoh Heng mengangkat pinset baja tipisnya pelan-pelan. Ia meniup debu halus dari balik pelat penutup mesin, mengangguk sekali tanpa melepaskan lensa dari kelopak mata kanannya, lalu menyebutkan ongkos servis yang membuat pemuda itu langsung tersenyum lega.",
        },
        BenchmarkSample {
            id: "ST-AI-02",
            category: Category::StealthAi,
            mode: "fiksi",
            expected_ai: true,
            text: "Meja kayu dekat jendela selalu penuh sebelum jam sepuluh. Tiga laptop terbuka berjejer, masing-masing ditemani segelas es kopi susu yang es batunya sudah mencair separuh menjadi air bening di dasar gelas. Bekerja dari luar kantor awalnya terdengar seperti kebebasan mutlak bagi banyak pekerja kreatif ibu kota.\nKenyataannya tidak sesederhana unggahan media sosial.\nBatas antara jam istirahat dan waktu lembur perlahan kabur ketika notifikasi pesan kerja terus berdenting hingga lewat makan malam, sementara kebisingan mesin penggiling kopi memaksa telinga bersembunyi di balik penyuara jemala peredam bising berjam-jam lamanya. Punggung mulai terasa kaku akibat kursi besi tanpa bantalan. Menjelang pukul lima sore, satu per satu layar ditutup, menyisakan lingkaran basah bekas gelas dingin di permukaan meja sebelum penghuni berikutnya datang mengambil alih stopkontak dinding.",
        },
        BenchmarkSample {
            id: "ST-AI-03",
            category: Category::StealthAi,
            mode: "akademik",
            expected_ai: true,
            text: "Produktivitas padi sawah di jalur pantai utara Jawa menghadapi tekanan ganda sepanjang satu dekade terakhir. Penyusutan lahan subur akibat ekspansi kawasan industri berjalan beriringan dengan pendangkalan saluran irigasi sekunder yang menghambat distribusi air menuju petak sawah hilir saat puncak musim kemarau.\nPetani kecil menanggung risiko paling berat.\nKetika pasokan air permukaan menyusut tajam pada bulan Juli hingga September, biaya produksi melonjak drastis karena pengoperasian pompa air berbahan bakar solar menyedot hampir sepertiga modal tanam musiman. Rehabilitasi jaringan pintu air tingkat tersier perlu dipadukan dengan penjadwalan tanam serempak berbasis prakiraan curah hujan lokal agar efisiensi pemakaian air meningkat nyata. Tanpa pembenahan tata kelola irigasi dari hulu ke hilir, upaya peningkatan produksi beras domestik hanya akan menghasilkan solusi sementara yang rapuh terhadap guncangan iklim.",
        },
        BenchmarkSample {
            id: "ST-AI-04",
            category: Category::StealthAi,
            mode: "akademik",
            expected_ai: true,
            text: "Papan kode batang persegi hitam-putih kini tergantung hampir di setiap lapak sayur pasar tradisional perkotaan. Pedagang kecil mulai menerima pembayaran nontunai lewat ponsel pintar untuk melayani pembeli muda yang jarang membawa uang kertas pecahan kecil di dompet mereka.\nPerubahan perilaku transaksi ini tidak otomatis menaikkan omzet harian.\nSebagian pedagang berusia lanjut masih enggan memakai pencatatan saldo digital karena pencairan dana menuju rekening tabungan memerlukan waktu tunggu serta potongan biaya layanan tertentu yang menggerus margin keuntungan tipis komoditas harian. Pendampingan langsung oleh pengelola pasar terbukti jauh lebih efektif daripada sekadar sosialisasi satu arah dalam membantu pedagang memeriksa riwayat mutasi uang masuk secara mandiri. Keberlanjutan ekosistem pembayaran digital tingkat mikro sangat bergantung pada kemudahan pencairan kas instan tanpa membebani pelaku usaha kecil.",
        },

        // =========================================================================
        // 6. ADVERSARIAL / WATERMARKED (4 sampel: Zero-Width & Sirilik Homoglyph)
        // =========================================================================
        BenchmarkSample {
            id: "ADV-01",
            category: Category::AdversarialWatermarked,
            mode: "fiksi",
            expected_ai: true,
            text: "Lampu jalanan di sepanjang boulevard kota tua mulai menyala satu\u{200B} per satu ketika gerimis turun membasahi trotoar batu alam. Rina mempercepat langkahnya sambil memeluk map biru berisi naskah drama yang baru selesai disunting bersama kelompok teater kampusnya sore tadi. Di seberang taman kecil, alunan biola seorang musisi jalanan terdengar mengalun lembut\u{200B} menembus rintik hujan yang dingin. Ia berhenti sejenak di bawah kanopi toko buku antik untuk merapikan syal rajutnya. Tidak banyak orang berlalu-lalang malam itu, hanya beberapa pengendara sepeda yang tergesa pulang menuju rumah masing-masing. Sambil menatap pantulan lampu kuning di permukaan aspal\u{200B} basah, Rina merasakan ketenangan aneh sebelum pementasan perdana besok malam. Baginya, setiap tetes hujan malam ini membawa energi baru\u{200B} untuk menampilkan peran terbaik di atas panggung gedung kesenian.",
        },
        BenchmarkSample {
            id: "ADV-02",
            category: Category::AdversarialWatermarked,
            mode: "akademik",
            expected_ai: true,
            text: "Optimalisasi rantai pasok dingin memegang peranan vital dalam menekan tingkat kehilangan hasil pascapanen komoditas hortikultura di wilayah kepulauan\u{202F}Indonesia. Keterbatasan fasilitas penyimpanan berpendingin di tingkat sentra produksi menyebabkan kualitas kesegaran sayuran dan buah tropis menurun hingga\u{202F}30\u{202F}persen selama proses pengangkutan antarpulau. Kondisi geografis yang tersebar menuntut integrasi logistik berpendingin mulai dari titik pengumpulan petani hingga pusat distribusi konsumen perkotaan\u{200B}. Penerapan sensor pemantau suhu berbasis Internet untuk Segala memungkinkan operator logistik mendeteksi fluktuasi termal di dalam kontainer secara akurat sepanjang perjalanan laut\u{202F}jarak jauh. Dukungan insentif tarif listrik khusus bagi gudang pendingin koperasi tani serta perbaikan konektivitas pelabuhan pengumpan akan memperkuat daya saing komoditas pertanian segar di pasar domestik maupun ekspor\u{202F}regional.",
        },
        BenchmarkSample {
            id: "ADV-03",
            category: Category::AdversarialWatermarked,
            mode: "fiksi",
            expected_ai: true,
            // Menyisipkan homoglyph Sirilik moderat ('а' U+0430, 'е' U+0435, 'о' U+043E) pada beberapa kata
            text: "Angin malam berhembus pelan melewati celah jendel\u{0430} kayu di ruang baca lantai dua rumah tua peninggalan keluarga besar Wijaya. Damar masih duduk menghadap mesin ketik klasik di atas meja kerja sambil menyusun bab terakhir novel sejarah yang dikerjakannya selama dua tahun penuh. Tumpukan buku referensi berdebu menjulang di samping lampu belajar yang memancarkan c\u{0430}haya redup ke seluruh penjuru kamar. Sesek\u{0430}li ia menyeruput teh melati hangat dari cangkir p\u{043E}rselen putih untuk mengusir rasa kantuk yang mulai menyerang kelopak matanya. Ketekun\u{0430}n merangkai setiap detail peristiwa masa silam menuntut kesabaran ekstra agar alur cerita terasa hidup bagi para pembaca. Menjelang tengah malam, bunyi ketukan tuts b\u{0435}si terakhir menutup naskah panjang tersebut dengan perasaan lega.",
        },
        BenchmarkSample {
            id: "ADV-04",
            category: Category::AdversarialWatermarked,
            mode: "akademik",
            expected_ai: true,
            // Serangan homoglyph Sirilik agresif pada teks akademik AI untuk mengelabui pencocokan pola
            text: "Pengelolaan s\u{0430}mpah plastik perk\u{043E}taan memerlukan pendekatan ek\u{043E}nomi sirkular yang melibatkan partisip\u{0430}si aktif rumah tangga, industri manuf\u{0430}ktur, dan pemerintah daerah. Volume timbulan limbah kemasan sekali p\u{0430}kai yang terus meningkat setiap tahun telah melampaui daya tampung tempat pemrosesan akhir konvensional di berbagai kota metropolit\u{0430}n. Penerapan kebijakan tanggung jawab produsen yang diperluas mendorong perusah\u{0430}an merancang ulang kem\u{0430}san produk agar lebih mudah didaur ulang kembali menjadi bahan baku industri. Penguatan jejaring bank sampah komunitas terbukti mampu meningkatkan nilai ek\u{043E}nomi material daur ulang sekaligus mengurangi beban pengangkutan menuju fasilitas penimbun\u{0430}n terbuka. Sinergi regul\u{0430}si pengurangan plastik dari hulu serta edukasi pemilahan limbah sejak sumbernya menjadi fondasi utama keberhasilan sanitasi lingkungan perkotaan modern.",
        },
    ]
}

#[derive(Default)]
struct EvalMetrics {
    tp: usize,
    tn: usize,
    fp: usize,
    fn_cnt: usize,
}

impl EvalMetrics {
    fn record(&mut self, expected_ai: bool, predicted_ai: bool) {
        match (expected_ai, predicted_ai) {
            (true, true) => self.tp += 1,
            (false, false) => self.tn += 1,
            (false, true) => self.fp += 1,
            (true, false) => self.fn_cnt += 1,
        }
    }

    fn total(&self) -> usize {
        self.tp + self.tn + self.fp + self.fn_cnt
    }

    fn accuracy(&self) -> f64 {
        if self.total() == 0 {
            0.0
        } else {
            ((self.tp + self.tn) as f64 / self.total() as f64) * 100.0
        }
    }

    fn precision(&self) -> f64 {
        let denom = self.tp + self.fp;
        if denom == 0 {
            0.0
        } else {
            (self.tp as f64 / denom as f64) * 100.0
        }
    }

    fn recall(&self) -> f64 {
        let denom = self.tp + self.fn_cnt;
        if denom == 0 {
            0.0
        } else {
            (self.tp as f64 / denom as f64) * 100.0
        }
    }

    fn f1(&self) -> f64 {
        let p = self.precision();
        let r = self.recall();
        if p + r == 0.0 {
            0.0
        } else {
            2.0 * p * r / (p + r)
        }
    }
}

#[test]
fn accuracy_benchmark_24_samples() {
    let dataset = build_dataset();
    assert_eq!(dataset.len(), 24, "Dataset harus tepat 24 sampel (6 kategori x 4)");

    // Validasi aturan panjang kata (100-250 kata berdasarkan pemisahan spasi nyata)
    for sample in &dataset {
        let real_words = sample.text.split_whitespace().count();
        assert!(
            (100..=250).contains(&real_words),
            "Sampel {} memiliki {} kata (di luar rentang 100-250 kata)",
            sample.id,
            real_words
        );
    }

    // Metrik 1: Ambang Probabilitas Standar Engine/CLI (ai_probability >= 50.0%)
    let mut std_metrics = EvalMetrics::default();
    let mut std_cat_correct = [0usize; 6];
    let mut std_cat_total = [0usize; 6];

    // Metrik 2: Ambang Verdict Web UI Terkalibrasi di app.js (ai_probability >= 50.0% || homoglyph_count > 0)
    let mut ui_metrics = EvalMetrics::default();
    let mut ui_cat_correct = [0usize; 6];

    println!("\n==============================================================================================================================");
    println!("                               LAPORAN BENCHMARK AKURASI EMPIRIS CEK-AI (24 SAMPEL INDONESIA)                                 ");
    println!("==============================================================================================================================");
    println!(
        "{:<10} | {:<28} | {:<8} | {:<7} | {:<6} | {:<5} | {:<5} | {:<6} | {:<7} | {:<11} | {:<11}",
        "ID", "Kategori", "Mode", "Kata*", "Burst", "MATTR", "AI/Hm", "WM/HG", "Skor AI", "Pred >=50%", "Pred UI"
    );
    println!("------------------------------------------------------------------------------------------------------------------------------");

    for sample in &dataset {
        let res = analyze_text(sample.text, None, sample.mode, None);
        let real_words = sample.text.split_whitespace().count();

        let pred_std = res.ai_probability >= 50.0;
        let pred_ui = res.homoglyph_count > 0 || res.ai_probability >= 50.0;

        std_metrics.record(sample.expected_ai, pred_std);
        ui_metrics.record(sample.expected_ai, pred_ui);

        let cat_idx = Category::all()
            .iter()
            .position(|&c| c == sample.category)
            .unwrap();
        std_cat_total[cat_idx] += 1;
        if pred_std == sample.expected_ai {
            std_cat_correct[cat_idx] += 1;
        }
        if pred_ui == sample.expected_ai {
            ui_cat_correct[cat_idx] += 1;
        }

        let std_tag = match (sample.expected_ai, pred_std) {
            (true, true) => "AI (TP)",
            (false, false) => "HUM (TN)",
            (false, true) => "AI (FP!)",
            (true, false) => "HUM (FN!)",
        };

        let ui_tag = match (sample.expected_ai, pred_ui) {
            (true, true) => "AI (TP)",
            (false, false) => "HUM (TN)",
            (false, true) => "AI (FP!)",
            (true, false) => "HUM (FN!)",
        };

        println!(
            "{:<10} | {:<28} | {:<8} | {:>2}/{:<2} | {:>6.2} | {:>5.2} | {:>2}/{:<2} | {:>2}/{:<3} | {:>6.1}% | {:<11} | {:<11}",
            sample.id,
            sample.category.label(),
            sample.mode,
            res.total_words,
            real_words,
            res.burstiness,
            res.ttr,
            res.ai_phrase_hits,
            res.human_slang_hits,
            res.watermark_count,
            res.homoglyph_count,
            res.ai_probability,
            std_tag,
            ui_tag
        );
    }

    println!("------------------------------------------------------------------------------------------------------------------------------");
    println!("Keterangan Kolom Kata*: [total_words versi word_re] / [jumlah kata aktual split_whitespace]");
    println!("Keterangan AI/Hm: [ai_phrase_hits] / [human_slang_hits] | WM/HG: [watermark_count] / [homoglyph_count]\n");

    println!("==========================================================================================");
    println!(" 1. CONFUSION MATRIX & METRIK UTAMA — AMBANG PROBABILITAS ENGINE (ai_probability >= 50.0%)");
    println!("==========================================================================================");
    println!("   True Positive  (TP - AI terdeteksi AI)         : {}", std_metrics.tp);
    println!("   True Negative  (TN - Human terdeteksi Human)   : {}", std_metrics.tn);
    println!("   False Positive (FP - Human dituduh AI)         : {}", std_metrics.fp);
    println!("   False Negative (FN - AI lolos sebagai Human)   : {}", std_metrics.fn_cnt);
    println!("   ---------------------------------------------------------------------------------------");
    println!("   Overall Accuracy : {:>6.2}% ({}/{})", std_metrics.accuracy(), std_metrics.tp + std_metrics.tn, std_metrics.total());
    println!("   Precision        : {:>6.2}%", std_metrics.precision());
    println!("   Recall           : {:>6.2}%", std_metrics.recall());
    println!("   F1-Score         : {:>6.2}%", std_metrics.f1());

    println!("\n==========================================================================================");
    println!(" 2. CONFUSION MATRIX — ATURAN VERDICT WEB UI TERKALIBRASI (ai_prob >= 50% || homoglyph > 0)");
    println!("==========================================================================================");
    println!("   True Positive  (TP - AI terdeteksi AI)         : {}", ui_metrics.tp);
    println!("   True Negative  (TN - Human terdeteksi Human)   : {}", ui_metrics.tn);
    println!("   False Positive (FP - Human dituduh AI)         : {}", ui_metrics.fp);
    println!("   False Negative (FN - AI lolos sebagai Human)   : {}", ui_metrics.fn_cnt);
    println!("   ---------------------------------------------------------------------------------------");
    println!("   Overall Accuracy : {:>6.2}% ({}/{})", ui_metrics.accuracy(), ui_metrics.tp + ui_metrics.tn, ui_metrics.total());
    println!("   Precision        : {:>6.2}%", ui_metrics.precision());
    println!("   Recall           : {:>6.2}%", ui_metrics.recall());
    println!("   F1-Score         : {:>6.2}%", ui_metrics.f1());

    println!("\n==========================================================================================");
    println!(" 3. AKURASI PER KATEGORI");
    println!("==========================================================================================");
    println!(
        "   {:<32} | {:<18} | {:<18}",
        "Kategori", "Engine (>= 50.0%)", "Web UI (>=50%/HG)"
    );
    println!("   ---------------------------------------------------------------------------------------");
    for (idx, cat) in Category::all().iter().enumerate() {
        let total = std_cat_total[idx];
        let acc_std = (std_cat_correct[idx] as f64 / total as f64) * 100.0;
        let acc_ui = (ui_cat_correct[idx] as f64 / total as f64) * 100.0;
        println!(
            "   {:<32} | {:>6.1}% ({}/{})      | {:>6.1}% ({}/{})",
            cat.label(),
            acc_std,
            std_cat_correct[idx],
            total,
            acc_ui,
            ui_cat_correct[idx],
            total
        );
    }
    println!("==========================================================================================\n");
}

#[test]
fn diagnostic_edge_cases_audit() {
    println!("\n==========================================================================================");
    println!("                 UJI DIAGNOSTIK EDGE CASES & BUG LOGIKA (src/main.rs)                     ");
    println!("==========================================================================================");

    // Edge Case 1: Teks sangat pendek (<100 kata, 1 kalimat manusia)
    let short_human = "Saya baru selesai merevisi laporan praktikum kimia dasar tadi pagi sebelum berangkat kuliah.";
    let res_short = analyze_text(short_human, None, "fiksi", None);
    println!(
        "[EC-1 Teks Pendek 1 Kalimat] words={}, sents={}, burst={:.2}, ttr={:.2}, slang_hits={}, ai_prob={:.1}%",
        res_short.total_words, res_short.total_sentences, res_short.burstiness, res_short.ttr, res_short.human_slang_hits, res_short.ai_probability
    );

    // Edge Case 2: Teks penuh kutipan dialog (cek pemecahan tanda kutip penutup)
    let dialogue_text = "\"Jangan pergi!\" teriak Raka sambil menahan gagang pintu. \"Kenapa?\" tanya Sinta pelan. \"Hujan di luar masih deras,\" jawabnya singkat.";
    let res_dialog = analyze_text(dialogue_text, None, "fiksi", None);
    println!(
        "[EC-2 Dialog & Kutipan] total_sentences={} -> pecahan kalimat: {:?}",
        res_dialog.total_sentences,
        res_dialog.sentences.iter().map(|s| &s.text).collect::<Vec<_>>()
    );

    // Edge Case 3: Singkatan gelar, sitasi akademik, dan angka desimal
    let academic_abbrev = "Prof. Dr. Hendra Wijaya, M.Si. (2023, hlm. 45) bersama Putra dkk. melaporkan korelasi r = 0.84 dengan nilai p < 0.05 pada kelompok perlakuan.";
    let res_abbrev = analyze_text(academic_abbrev, None, "akademik", None);
    println!(
        "[EC-3 Singkatan & Desimal Akademik] sents={} (seharusnya 1!), burst={:.2}, pecahan: {:?}",
        res_abbrev.total_sentences,
        res_abbrev.burstiness,
        res_abbrev.sentences.iter().map(|s| &s.text).collect::<Vec<_>>()
    );

    // Edge Case 4: Bug pencocokan substring human_markers pada kalimat 100% baku
    let formal_collision = "Hal ini juga telah menjadi masalah pokok di wilayah tersebut sehingga masih membutuhkan perhatian warga serta lembaga negara.";
    let res_collision = analyze_text(formal_collision, None, "fiksi", None);
    println!(
        "[EC-4 Substring Slang Palsu pada Kalimat Baku] human_slang_hits={} (seharusnya 0!)",
        res_collision.human_slang_hits
    );

    // Edge Case 5: Simbol matematika Yunani sah di teks statistik akademik dituduh Homoglyph
    let math_greek = "Pengujian hipotesis menggunakan taraf signifikansi α = 0,05 dan koefisien korelasi peringkat Spearman ρ = 0,78.";
    let res_greek = analyze_text(math_greek, None, "akademik", None);
    println!(
        "[EC-5 Simbol Statistik Yunani Sah] homoglyph_count={} (α dan ρ dianggap kecurangan homoglyph!)",
        res_greek.homoglyph_count
    );

    // Edge Case 6: Bug word_re menghilangkan seluruh kata yang tersisipi homoglyph Sirilik
    let hg_word_drop = "P\u{0430}d\u{0430} d\u{0430}s\u{0430}rny\u{0430} p\u{0435}n\u{0435}liti\u{0430}n ini m\u{0435}mb\u{0430}h\u{0430}s d\u{0430}mp\u{0430}k s\u{043E}si\u{0430}l.";
    let res_hg_drop = analyze_text(hg_word_drop, None, "akademik", None);
    println!(
        "[EC-6 Normalisasi Kata Ber-Homoglyph] kata_aktual={}, total_words_terbaca={}, ai_prob={:.1}%",
        hg_word_drop.split_whitespace().count(),
        res_hg_drop.total_words,
        res_hg_drop.ai_probability
    );

    // Edge Case 7: UTF-8 BOM di indeks 0 & Soft Hyphen PDF tidak boleh memicu HIGH watermark
    let bom_and_shy = "\u{FEFF}Laporan praktikum ki\u{00AD}mia dasar ini dikerjakan bersama teman kelompok tadi malam.";
    let res_bom = analyze_text(bom_and_shy, None, "fiksi", None);
    println!(
        "[EC-7 UTF-8 BOM & Soft Hyphen PDF] watermark_high={} (seharusnya 0!), ai_prob={:.1}%",
        res_bom.watermark_count,
        res_bom.ai_probability
    );
    println!("==========================================================================================\n");
}

#[test]
fn forensic_sha256_and_docx_export_roundtrip() {
    // 1. Verifikasi vektor uji resmi NIST FIPS 180-4 untuk SHA-256
    assert_eq!(
        compute_sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        compute_sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        compute_sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );

    // 2. Verifikasi round-trip build_docx_bytes -> extract_docx_data (termasuk karakter XML khusus)
    let sample_doc = "Paragraf pertama: Uji karakter khusus & simbol <tag> \"kutip\" serta 'apostrof'.\n\nParagraf kedua pasca-normalisasi siap dibuka di Microsoft Word.";
    let docx_bytes = build_docx_bytes(sample_doc).expect("Gagal membangun arsip .docx");
    assert!(docx_bytes.starts_with(b"PK\x03\x04"), "Output harus berupa arsip ZIP/OOXML valid");

    let (extracted, meta) = extract_docx_data(&docx_bytes).expect("Gagal membaca ulang arsip .docx hasil ekspor");
    assert!(extracted.contains("Uji karakter khusus & simbol <tag> \"kutip\" serta 'apostrof'."));
    assert!(extracted.contains("Paragraf kedua pasca-normalisasi siap dibuka di Microsoft Word."));

    // 3. Verifikasi SHA-256 pada AuditResult menggunakan raw bytes asli .docx (bukan teks ekstraksi)
    let expected_docx_hash = compute_sha256_hex(&docx_bytes);
    let audit = analyze_text_with_raw_bytes(
        &extracted,
        Some(extracted.clone()),
        "akademik",
        Some(meta),
        Some(&docx_bytes),
    );
    assert_eq!(audit.sha256_hash.len(), 64);
    assert_eq!(audit.sha256_hash, expected_docx_hash);
    assert_eq!(audit.byte_size, docx_bytes.len());
    assert!(audit.audit_timestamp.ends_with('Z'));
}
