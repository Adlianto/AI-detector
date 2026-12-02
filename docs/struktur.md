# Dokumentasi Arsitektur & Panduan Pengembangan (`CEK-AI`)

**Nama Proyek:** `cek-ai` (`CEK-AI — Forensic Text & Document Auditor`)  
**Versi:** `0.1.0` (Rust Edition `2024`)  
**Terakhir Diperbarui:** 2 Desember 2026  
**Dokumen Terkait:** [docs/audit.md](file:///c:/laragon/www/cek-ai/docs/audit.md) | [docs/laporan.md](file:///c:/laragon/www/cek-ai/docs/laporan.md) | [docs/list.md](file:///c:/laragon/www/cek-ai/docs/list.md)

---

## 1. Identitas & Gambaran Umum Proyek

**CEK-AI** adalah perangkat lunak auditor forensik teks dan dokumen berbasis bahasa **Rust** yang dirancang khusus untuk menganalisis naskah berbahasa Indonesia—baik karya kreatif (cerpen/novel) maupun tulisan ilmiah (skripsi, tesis, makalah, dan jurnal). Engine ini memadukan analisis stilometri statistik ringan, forensik karakter Unicode, pemeriksaan metadata OOXML `.docx`, dan pembuktian integritas kriptografi dalam satu biner eksekusi tunggal.

### Prinsip Desain Utama
1. ***Local-First* & Privasi Penuh:** Seluruh proses ekstraksi dokumen, pemindaian forensik, kalkulasi probabilitas AI, hingga pembuatan berkas `.docx` dan laporan HTML berlangsung **100% di mesin lokal**. Tidak ada satu byte pun teks pengguna yang dikirim ke API *cloud* atau layanan pihak ketiga.
2. ***Zero Heavy Dependencies*:** Hanya bergantung pada 6 crate ringan di [Cargo.toml](file:///c:/laragon/www/cek-ai/Cargo.toml) (`zip`, `quick-xml`, `regex`, `tiny_http`, `serde`, `serde_json`). Tidak memerlukan *runtime* Python, model Machine Learning berukuran gigabyte, maupun GPU. Algoritma kriptografi **SHA-256 (FIPS 180-4)**, decoder **Base64**, dan generator timestamp **ISO-8601 UTC** diimplementasikan secara mandiri di Rust murni.
3. **Antarmuka *Swiss Editorial*:** Mengusung desain minimalis bergrid tegas, tipografi kontras tinggi (*Inter* + *IBM Plex Mono* dengan *fallback* sistem *offline-safe*), dan hirarki informasi ala lembar audit forensik resmi.
4. **Dukungan Mode Ganda (Web UI & CLI):**
   - **Mode Web UI Lokal (`http://127.0.0.1:8080`):** Aktif saat biner dijalankan tanpa argumen file (`cek-ai.exe`), otomatis membuka antarmuka web di browser Windows dan menyajikan aset HTML/CSS/JS yang tertanam langsung di dalam biner.
   - **Mode CLI:** Aktif saat menerima argumen path berkas (`.txt` atau `.docx`), mendukung pemilihan profil analisis lewat flag `--mode` / `-m`:
     ```bash
     cek-ai naskah.docx --mode akademik
     cek-ai cerpen.txt -m fiksi
     cek-ai laporan.docx --mode=akademik
     ```
     Keluaran CLI menampilkan skor AI/Human, jumlah *watermark* & *homoglyph*, sidik jari kriptografi `SHA-256` beserta ukuran byte file, serta evaluasi kewajaran metadata `.docx`.

---

## 2. Daftar Fitur & Fungsi Utama

Seluruh fitur berikut telah terimplementasi dan aktif pada basis kode saat ini:

| Fitur | Lokasi Implementasi | Kegunaan Praktis |
| :--- | :--- | :--- |
| **Dual-Mode Linguistic Auditor (`fiksi` vs `akademik`)** | `analyze_text_with_raw_bytes` di [src/lib.rs](file:///c:/laragon/www/cek-ai/src/lib.rs#L977-L1396) | Menyesuaikan titik pusat *burstiness*, bobot konektor PUEBI vs klise LLM, penanda bahasa percakapan, serta *Human Empirical Anchors* agar tulisan ilmiah baku manusia tidak salah dituduh AI. |
| **Forensik Metadata `.docx` (`core.xml` & `app.xml`)** | `extract_docx_data`, `evaluate_metadata` di [src/lib.rs](file:///c:/laragon/www/cek-ai/src/lib.rs#L521-L654) | Membaca *creator*, *lastModifiedBy*, waktu pembuatan/modifikasi, jumlah revisi, aplikasi pembuat, dan `TotalTime` untuk menghitung kecepatan ketik (WPM) dan mendeteksi anomali *copy-paste* massal (`NORMAL`, `SUSPICIOUS` > 50 WPM, `ANOMALY` 0 menit atau > 85 WPM untuk dokumen $\ge 250$ kata). |
| **Pemindai Watermark Unicode** | `scan_watermarks` di [src/lib.rs](file:///c:/laragon/www/cek-ai/src/lib.rs#L677-L725) | Mendeteksi karakter tak kasatmata (`U+200B`, `U+200C`, `U+200D` non-emoji, `U+2060`, `U+FEFF` tengah teks, `U+202F`) sebagai tingkat `HIGH`, `U+00AD` & `U+00A0` sebagai `MEDIUM`, serta tipografi LLM (`—`, `–`, `“`, `”`) sebagai `LOW`. Mengabaikan UTF-8 BOM sah di indeks `0`. |
| **Detektor Homoglyph Anti-Cheat (Kontekstual)** | `scan_homoglyphs` di [src/lib.rs](file:///c:/laragon/www/cek-ai/src/lib.rs#L736-L785) | Mendeteksi 38 huruf Sirilik dan Yunani penyamar aksara Latin (`HOMOGLYPHS`) secara kontekstual hanya pada token *mixed-script* (bercampur dengan huruf Latin ASCII), sehingga simbol matematika/statistik berdiri sendiri (`α`, `ρ`) tidak memicu *False Positive*. |
| **Normalisasi Tipografi Otomatis** | `#applyNormBtn` di [src/UI/app.js](file:///c:/laragon/www/cek-ai/src/UI/app.js#L159-L216) | Pembersihan satu klik dengan 4 opsi selektif: hapus *zero-width/watermark*, konversi *homoglyph mixed-script* ke Latin, normalisasi tipografi LLM (`—`, `–`, kutip lengkung, elipsis `…`), dan perapian spasi ganda/ujung baris, lalu langsung menjalankan audit ulang. |
| **Interactive Sentence Inspector (*Click-to-Jump*)** | `renderSentenceStream`, `jumpToEditorSentence` di [src/UI/app.js](file:///c:/laragon/www/cek-ai/src/UI/app.js#L494-L557) | Menampilkan sorotan per kalimat berdasarkan status (`homoglyph`, `watermark`, `ai`, `suspect`, `human`), dilengkapi filter chip, *tooltip* alasan deteksi, dan lompatan *scroll* + seleksi otomatis pada `<textarea>` editor menggunakan *mirror div* pengukur tinggi teks. |
| **Sidik Jari Kriptografi SHA-256** | `compute_sha256_hex` di [src/lib.rs](file:///c:/laragon/www/cek-ai/src/lib.rs#L225-L317), `#hashBox` di [src/UI/app.js](file:///c:/laragon/www/cek-ai/src/UI/app.js#L418-L438) | Menghasilkan checksum SHA-256 (64 karakter hex) dari *raw bytes* asli dokumen sebagai bukti autentisitas bahwa berkas tidak dimodifikasi setelah diaudit, dilengkapi tombol salin cepat di tab **Forensik**. |
| **Export Laporan Audit Resmi (HTML / Print-to-PDF)** | `generateForensicReportHtml`, `exportForensicReport` di [src/UI/app.js](file:///c:/laragon/www/cek-ai/src/UI/app.js#L559-L915) | Membuat dan membuka/mengunduh sertifikat audit HTML mandiri (*offline-ready*, tata letak Swiss Editorial A4 + `@media print` + tombol *"Cetak / Simpan PDF"*) berisi identitas file, SHA-256, vonis, metrik, metadata `.docx`, tabel watermark/homoglyph, dan daftar kalimat terdeteksi. |
| **Download Dokumen Ter-normalisasi (`.txt` & `.docx`)** | `build_docx_bytes` di [src/lib.rs](file:///c:/laragon/www/cek-ai/src/lib.rs#L369-L457), `POST /api/export-docx` di [src/main.rs](file:///c:/laragon/www/cek-ai/src/main.rs#L85-L115) | Mengunduh isi editor saat ini langsung sebagai `<nama>_clean.txt` (UTF-8 murni) atau `<nama>_clean.docx` (arsip OOXML valid yang dapat dibuka normal di Microsoft Word, LibreOffice, dan Google Docs). |

---

## 3. Struktur Direktori & Tanggung Jawab Modul

```text
cek-ai/
├── .gitignore                      # Pengecualian artefak build (/target)
├── Cargo.toml                      # Manifes paket Rust (edition 2024) & 6 crate ringan
├── Cargo.lock                      # Pengunci versi dependensi deterministik
├── src/
│   ├── lib.rs                      # Core library: forensik, stilometri, SHA-256, OOXML parser/writer
│   ├── main.rs                     # Entrypoint biner: HTTP server (tiny_http), bundling UI & CLI
│   └── UI/
│       ├── index.html              # Kerangka tata letak split-pane Swiss Editorial
│       ├── style.css               # Sistem desain token warna, komponen sidebar & popover
│       └── app.js                  # State frontend, API client, Inspector, Normalizer & Report Exporter
├── tests/
│   └── accuracy_benchmark.rs       # Suite uji empiris 24 sampel, 7 edge cases, NIST SHA-256 & OOXML round-trip
└── docs/
    └── struktur.md                 # Dokumen arsitektur & panduan pengembangan ini
```

### Tanggung Jawab Spesifik per File
- **[Cargo.toml](file:///c:/laragon/www/cek-ai/Cargo.toml):** Mendefinisikan paket `cek-ai` v0.1.0 dan 6 dependensi: `zip = "2.2"`, `quick-xml = "0.37"`, `regex = "1.11"`, `tiny_http = "0.12"`, `serde = "1.0"` (`derive`), dan `serde_json = "1.0"`.
- **[src/lib.rs](file:///c:/laragon/www/cek-ai/src/lib.rs):** Mengekspos seluruh tipe data (`AuditRequest`, `ExportDocxRequest`, `DocxMetadata`, `WatermarkHit`, `HomoglyphHit`, `SentenceAnnotation`, `AuditResult`), tabel `HOMOGLYPHS`, fungsi forensik (`compute_sha256_hex`, `scan_watermarks`, `scan_homoglyphs`, `normalize_for_analysis`), ekstraktor & generator `.docx` (`extract_docx_data`, `evaluate_metadata`, `build_docx_bytes`), serta mesin penilaian utama (`analyze_text`, `analyze_text_with_raw_bytes`). Seluruh pola regex dikompilasi satu kali per proses melalui `std::sync::OnceLock<Regex>`.
- **[src/main.rs](file:///c:/laragon/www/cek-ai/src/main.rs):** Menanamkan berkas statis frontend lewat `include_str!`, menjalankan server HTTP lokal `tiny_http` di `127.0.0.1:8080`, memproses endpoint `POST /api/audit` dan `POST /api/export-docx`, serta mem-parsing argumen CLI (`parse_cli_args`).
- **[src/UI/index.html](file:///c:/laragon/www/cek-ai/src/UI/index.html):** Struktur dua panel (*Editor Pane* di kiri dengan footer aksi *Reset / Normalisasi / Salin / Unduh Teks / Jalankan Audit*; *Inspector Sidebar* di kanan dengan *Score Hero*, tombol *Export Laporan*, dan 3 tab: *Ringkasan*, *Forensik*, *Kalimat*).
- **[src/UI/style.css](file:///c:/laragon/www/cek-ai/src/UI/style.css):** Variabel CSS Swiss Editorial (`--canvas`, `--sidebar`, `--ink`, `--ok`, `--suspect`, `--warn`, `--wm`, `--cheat`), tata letak responsif (`@media (max-width: 960px)`), serta gaya sorotan kalimat (`.sent-ai`, `.sent-suspect`, `.sent-watermark`, `.sent-homoglyph`, `.glyph-hit`).
- **[src/UI/app.js](file:///c:/laragon/www/cek-ai/src/UI/app.js):** Mengelola siklus unggah *drag-and-drop*/file picker, penyimpanan `currentDocxBase64` agar perpindahan mode tidak menghilangkan metadata & SHA-256 `.docx`, pemetaan *verdict* (`getVerdictInfo`), *Normalizer* sisi klien, *Sentence Inspector* (*click-to-jump*), pengunduh `.txt`/`.docx`, dan pembangun laporan HTML mandiri.
- **[tests/accuracy_benchmark.rs](file:///c:/laragon/www/cek-ai/tests/accuracy_benchmark.rs):** Menjalankan 3 integration test: `accuracy_benchmark_24_samples`, `diagnostic_edge_cases_audit`, dan `forensic_sha256_and_docx_export_roundtrip`.

---

## 4. Arsitektur & Cara Kerja Sistem (*End-to-End*)

```mermaid
flowchart TD
    A["Input Pengguna (Drag & Drop .docx/.txt, Editor Web, atau CLI)"] --> B{"Format Sumber"}
    B -- ".docx (Base64 / File)" --> C["decode_base64() -> Raw Bytes"]
    C --> D["extract_docx_data() via ZipArchive + quick-xml"]
    B -- ".txt / Manual" --> E["UTF-8 Raw Bytes & Teks"]
    D --> F["analyze_text_with_raw_bytes(text, mode, metadata, raw_bytes)"]
    E --> F

    subgraph Engine["Dual-Track Pipeline (src/lib.rs)"]
        F --> G1["Jalur 1: Raw Forensics\n- compute_sha256_hex(raw_bytes)\n- scan_watermarks()\n- scan_homoglyphs() Mixed-Script\n- split_sentences_preserving_slices()"]
        F --> G2["Jalur 2: Normalized Stylometry\n- normalize_for_analysis()\n- word_regex() OnceLock\n- Burstiness + Trimmed CV\n- MATTR-50 (O(N))\n- Morfologi & Empirical Anchors"]
        G1 --> H["Agregasi Skor Terkalibrasi + Forensic Floor (>=82%)"]
        G2 --> H
    end

    H --> I["AuditResult JSON / Output CLI"]
    I --> J["Web UI: Score Hero, Tab Forensik SHA-256, Sentence Inspector"]
    J --> K1["Export Laporan HTML Mandiri (Print-to-PDF A4)"]
    J --> K2["Normalisasi Editor -> Unduh .txt atau POST /api/export-docx (ZipWriter)"]
```

### 4.1 Arsitektur Server, Single-Binary Bundling & Endpoint API
Saat dikompilasi dengan `cargo build --release`, [src/main.rs](file:///c:/laragon/www/cek-ai/src/main.rs#L11-L13) menyisipkan seluruh aset antarmuka langsung ke dalam segmen data biner menggunakan:
```rust
const INDEX_HTML: &str = include_str!("UI/index.html");
const STYLE_CSS: &str = include_str!("UI/style.css");
const APP_JS: &str = include_str!("UI/app.js");
```
Hasilnya adalah satu file eksekusi portabel (`cek-ai.exe`) tanpa perlu membawa folder `src/UI/` saat distribusi. Server `tiny_http` mendengarkan di `127.0.0.1:8080` dengan rute berikut:

| Metode & Rute | Input | Output & Perilaku |
| :--- | :--- | :--- |
| `GET /` | — | Menyajikan `INDEX_HTML` (`text/html; charset=utf-8`). |
| `GET /style.css` | — | Menyajikan `STYLE_CSS` (`text/css; charset=utf-8`). |
| `GET /app.js` | — | Menyajikan `APP_JS` (`application/javascript; charset=utf-8`). |
| `POST /api/audit` | JSON `AuditRequest`: `{ content, is_docx_base64, mode }` | Jika `.docx`, decode Base64 ke *raw bytes*, ekstrak teks & metadata, lalu jalankan `analyze_text_with_raw_bytes(..., Some(&bytes))`. Mengembalikan JSON `AuditResult`. |
| `POST /api/export-docx` | JSON `ExportDocxRequest`: `{ content, filename }` | Merakit arsip OOXML `.docx` melalui `build_docx_bytes(&content)` dan mengembalikannya dengan header `Content-Type: application/vnd.openxmlformats-officedocument.wordprocessingml.document` serta `Content-Disposition: attachment`. |

### 4.2 Pipeline Analisis Teks (*Dual-Track Normalization*)
Agar serangan manipulasi karakter tidak merusak perhitungan statistik sekaligus tetap menampilkan posisi kalimat asli di UI, engine memisahkan proses menjadi dua jalur:
1. **Jalur 1 — Forensik Teks Mentah & Pemecahan Kalimat Berbasis *Byte-Offset*:**
   - Menghitung `sha256_hash` dan `byte_size` dari `raw_bytes` asli (atau `text.as_bytes()`).
   - Memindai watermark (`scan_watermarks`) dan homoglyph kontekstual (`scan_homoglyphs`: hanya menandai aksara Sirilik/Yunani yang berada di dalam token kata bersama huruf Latin ASCII).
   - `split_sentences_preserving_slices(text)` menyalin byte teks asli ke buffer sementara lalu menimpa titik (`.`, 1 byte ASCII `0x2E`) pada angka desimal/ribuan (`\d\.\d`), singkatan umum/akademik (`Prof.`, `Dr.`, `dkk.`, `hlm.`, `No.`, `UU.`, `PT.`, `Rp.`, dll.), dan gelar bertitik ganda (`M.Si.`, `S.H.`, `et al.`) dengan byte tunggal `0x1F`. Karena panjang byte tetap 1:1 dengan `text` asli, *slice* kalimat yang dihasilkan dari regex penyerap kutip penutup (`[^.!?\n]+[.!?]+(?:["')\]»]|”|’)*`) mempertahankan teks mentah 100% identik sehingga `fullText.indexOf(s.text)` di *Sentence Inspector* selalu presisi.
2. **Jalur 2 — Normalisasi Pra-Analisis & Tokenisasi Unicode:**
   - `normalize_for_analysis` menghapus karakter *zero-width* & *soft hyphen*, mengubah `U+202F`/`U+00A0` menjadi spasi ASCII, menormalkan kutip lengkung/dash, dan mengembalikan huruf homoglyph *mixed-script* menjadi padanan ASCII Latin.
   - Tokenisasi kata memakai `word_regex()` (`[\p{L}\p{N}]+(?:['-][\p{L}\p{N}]+)*`) yang dikompilasi satu kali lewat `OnceLock<Regex>` sehingga kata ber-homoglyph tidak pernah hilang dan latensi pemindaian sangat cepat.

### 4.3 Rumus & Sinyal Statistik Terkalibrasi (`src/lib.rs`)
Skor probabilitas AI akhir (`ai_probability`) dibatasi pada rentang `0.0`–`99.0` dengan komponen aktual sebagai berikut:

1. **Skor Dasar (*Prior*):** `49.0` untuk dokumen normal (`42.0` bila `< 40` kata dan bersih dari watermark, homoglyph, maupun frasa AI; `0.0` bila kosong).
2. ***Effective Burstiness* & *Short-Text Damping*:**
   - Menggabungkan koefisien variasi standar ($\sigma / \mu$) dan *Trimmed Burstiness* (membuang 1 kalimat terpendek dan 1 terpanjang bila `total_sentences >= 5` guna meredam trik injeksi satu kalimat sangat pendek pada *Stealth AI*):
     $$B_{\text{eff}} = 0{,}65 \cdot B_{\text{raw}} + 0{,}35 \cdot B_{\text{trimmed}}$$
   - Kontribusi kontinu: `((burst_center - effective_burst) * 55.0).clamp(-18.0, 22.0) * sent_damping`, dengan `burst_center = 0.35` (`akademik`) atau `0.50` (`fiksi`).
   - *Short-Text Damping*: `sent_damping = 0.0` untuk 1 kalimat, `(total_sentences - 1) / 4.0` untuk 2–4 kalimat, dan `1.0` untuk $\ge 5$ kalimat.
3. ***MATTR-50* (*Moving-Average Type-Token Ratio*):**
   - Menghitung rata-rata rasio kata unik pada jendela geser 50 kata dalam kompleksitas $O(N)$ (invarian terhadap panjang dokumen), terpusat pada rata-rata empiris bahasa Indonesia `0.945`: `((0.945 - ttr) * 90.0).clamp(-5.0, 7.0)` (aktif jika `total_words >= 50`).
4. **Densitas Frasa AI, Em-Dash & Slang Berbatas Kata (`\b`):**
   - Pembagi densitas: `norm_units = (total_words / 150.0).max(0.75)`.
   - Memisahkan konektor baku PUEBI (`mild_puebi_connectors`: bobot `2.5` di `akademik` / `4.5` di `fiksi`) dari frasa retoris klise LLM (`strong_ai_patterns` & `fiction_ai_patterns`: bobot `7.5` / `7.0`).
   - Em-dash (`—` $\ge 2$) menambah hingga `+8.0`. Pada mode non-akademik, `human_slang_regex` berbatas kata `\b...\b` (tanpa partikel `"lah"` bebas) mengurangi `5.5 / norm_units` (maks `-24.0`).
5. **Sinyal Struktur, Morfologi *Anti-Stealth AI* & *Human Empirical Anchors*:**
   - Rasio kalimat berirama seragam (`uniform_rhythm_count`, 3 kalimat berurutan selisih $\le 2$ kata dengan panjang $\ge 10$ kata) menambah hingga `+9.0`; kalimat non-dialog panjang ($\ge 25$ kata di mode `fiksi`) menambah hingga `+11.0`.
   - **Mode `akademik`:** Memindai 4 kategori *Human Empirical Anchors* (`count_academic_empirical_anchors`: sitasi nama-tahun/`dkk.`/`hlm.`, rujukan pasal/UU, angka desimal & uji statistik, serta cakupan sampel/periode tahun). Keberadaan jangkar memberi kredit hingga **`-30.0`**; sebaliknya, esai akademik $\ge 80$ kata dengan `0` jangkar empiris namun padat nominalisasi abstrak (`pe-...-an`, `ke-...-an`, `-isasi`, `-itas`), kata panjang (`avg_word_len >= 6.4`), dan diksi normatif LLM dikenai penalti hingga **`+24.0`**.
   - **Mode `fiksi`:** Mengukur `avg_word_len` (pusat `5.65–5.95` huruf/kata) serta kepadatan morfologi formal (`abstract_nom_ratio * 1.4 + formal_verb_ratio` untuk sirkumfiks `me-/di-...-kan/-i`), diredam faktor `word_conf = (total_words / 60.0).min(1.0)`. Dialog multi-giliran alami (`quoted_turn_count >= 3`) mendapat kredit `-9.0`.
6. ***Forensic Floor* & Sinkronisasi *Verdict* UI:**
   - Watermark `HIGH` dan homoglyph *mixed-script* menambah `+6.0` per temuan (maks `+35.0`), dan jika `watermark_count >= 2 || homoglyph_count >= 1`, skor dikunci minimal **`82.0%`** (*Forensic Floor*).
   - Batas keputusan tersinkronisasi di [src/UI/app.js](file:///c:/laragon/www/cek-ai/src/UI/app.js#L353-L384): `homoglyph_count > 0` $\rightarrow$ **Manipulasi Homoglyph**, `< 45%` $\rightarrow$ **Manusia**, `45%–49,9%` $\rightarrow$ **Meragukan / Campuran**, dan `>= 50%` $\rightarrow$ **Terindikasi AI**.

### 4.4 OOXML `.docx` Parser & Generator
- **Parser (`extract_docx_data`):** Membuka byte `.docx` via `zip::ZipArchive`, lalu menggunakan `quick_xml::Reader` secara *streaming* untuk membaca elemen `<w:t>` dan jeda paragraf `</w:p>` dari `word/document.xml`, serta mengekstrak field dari `docProps/core.xml` (`creator`, `lastModifiedBy`, `revision`, `created`, `modified`) dan `docProps/app.xml` (`TotalTime`, `Application`).
- **Generator (`build_docx_bytes`):** Menggunakan `zip::ZipWriter` (`CompressionMethod::Deflated`) untuk menulis 5 bagian OOXML standar (`[Content_Types].xml`, `_rels/.rels`, `word/_rels/document.xml.rels`, `word/styles.xml`, dan `word/document.xml` dengan ukuran halaman A4, `xml:space="preserve"`, dan `escape_xml_text` untuk karakter `&`, `<`, `>`, `"`, `'` serta penyaringan kontrol ilegal XML 1.0).

---

## 5. Evaluasi Akurasi Empiris & Batasan Sistem

Pengujian objektif dijalankan melalui `cargo test -- --nocapture --test-threads=1` menggunakan dataset independen berisi **24 sampel bahasa Indonesia** (106–138 kata per sampel, 6 kategori $\times$ 4 sampel) di [tests/accuracy_benchmark.rs](file:///c:/laragon/www/cek-ai/tests/accuracy_benchmark.rs).

### 5.1 Confusion Matrix & Metrik Utama (Sebelum vs Sesudah Kalibrasi)

| Metrik Evaluasi (24 Sampel) | Engine Awal (`>=50%`) | Web UI Awal (`>35%`) | **Engine & Web UI Saat Ini (`>=50%`)** | Peningkatan |
| :--- | :---: | :---: | :---: | :---: |
| **True Positive (TP)** | 12 | 12 | **15** | `+3` |
| **True Negative (TN)** | 7 | 5 | **8** | `+1` / `+3` |
| **False Positive (FP)** | 1 | 3 | **0** | **`-1` / `-3` (Nol FP)** |
| **False Negative (FN)** | 4 | 4 | **1*** | `-3` |
| **Overall Accuracy** | 79,17% (19/24) | 70,83% (17/24) | **95,83% (23/24)** | **`+16,66%` / `+25,00%`** |
| **Precision** | 92,31% | 80,00% | **100,00%** | **`+7,69%` / `+20,00%`** |
| **Recall** | 75,00% | 75,00% | **93,75%** | **`+18,75%`** |
| **F1-Score** | 82,76% | 77,42% | **96,77%** | **`+14,01%` / `+19,35%`** |

*\*Satu-satunya FN biner (`ST-AI-01`, Stealth AI fiksi) mencetak skor **47,2%**, sehingga di Web UI tetap berada pada pita peringatan kuning **"Meragukan / Campuran (45%–49,9%)"**.*

### 5.2 Akurasi per Kategori & Verifikasi Uji Diagnostik

| Kategori (4 Sampel / Kategori) | Akurasi Pra-Kalibrasi (Engine / UI) | **Akurasi Saat Ini (Engine & UI)** |
| :--- | :---: | :---: |
| **1. Human — Fiksi Natural** | 100,0% / 75,0% | **100,0% (4/4)** |
| **2. Human — Akademik Formal** | 75,0% / 50,0% | **100,0% (4/4)** |
| **3. Raw AI — Fiksi Standar** | 100,0% / 100,0% | **100,0% (4/4)** |
| **4. Raw AI — Akademik Standar** | 100,0% / 100,0% | **100,0% (4/4)** |
| **5. Stealth AI (Anti-Deteksi)** | 0,0% / 0,0% | **75,0% (3/4)** |
| **6. Adversarial / Watermarked** | 100,0% / 100,0% | **100,0% (4/4)** *(100% kata utuh)* |

**Ringkasan Verifikasi Edge Cases & Forensik (`cargo test` — 3 passed, 0 failed):**
- `EC-1` (1 kalimat manusia pendek, 13 kata): **`42,6%`** (Manusia, turun dari 62,0% FP).
- `EC-2` (Dialog penuh tanda kutip): Kutip penutup terserap utuh tanpa pecahan kutip yatim.
- `EC-3` (Singkatan gelar `Prof. Dr. ... M.Si.`, `dkk.`, `hlm. 45`, desimal `0.84` / `0.05`): Tepat **`1` kalimat** (sebelumnya pecah menjadi 9).
- `EC-4` (Kalimat baku mengandung *adalah/masalah/juga/masih/kebutuhan*): **`0` hit slang palsu** (sebelumnya 10).
- `EC-5` (Simbol statistik Yunani `α = 0,05` dan `ρ = 0,78`): **`0` homoglyph palsu** (sebelumnya 2).
- `EC-6` (Kata ber-homoglyph Sirilik): **`7/7` kata terbaca utuh** (sebelumnya 1/7) dengan `ai_prob = 84,0%`.
- `EC-7` (UTF-8 BOM `U+FEFF` indeks 0 & *soft hyphen* PDF `U+00AD`): **`0` HIGH watermark**, `ai_prob = 43,2%`.
- `forensic_sha256_and_docx_export_roundtrip`: Lulus 3 vektor uji resmi **NIST FIPS 180-4** dan uji *round-trip* `build_docx_bytes` $\rightarrow$ `extract_docx_data` termasuk karakter khusus XML `& < > " '`.

### 5.3 Batasan Pendekatan Statistik *Rule-Based*
Pengguna dan pengembang wajib memahami batasan bawaan metode statistik non-ML ini:
1. **Parafrase Total oleh Manusia (*Human-in-the-Loop*):** Jika draf AI disunting ulang secara ekstensif oleh manusia (mengubah struktur klausa, menambahkan detail empiris konkret, serta membuang kosakata abstrak generik), jejak statistiknya secara alami akan menyerupai tulisan manusia—dan skor rendah mencerminkan dominasi suntingan manusia tersebut.
2. **Teks Sangat Pendek (`< 60` kata / 1–2 kalimat):** Informasi ritme kalimat dan variasi kosakata terlalu sedikit untuk menyimpulkan asal teks secara meyakinkan; sistem sengaja meredam bobot statistik (*Short-Text Damping*) guna menghindari tuduhan palsu.
3. **Kalibrasi Bahasa Indonesia:** Pola morfologi (`pe-...-an`, `me-...-kan`), daftar singkatan, dan *slang markers* dikalibrasi khusus untuk bahasa Indonesia; dokumen berbahasa Inggris murni atau campuran intensif akan memiliki akurasi lebih rendah.
4. **Sifat Probabilistik:** Skor AI harus dibaca sebagai **indikator awal pendukung investigasi**, bukan vonis tunggal tanpa meninjau bukti forensik lain (metadata `TotalTime` `.docx`, jejak watermark/homoglyph, atau riwayat revisi penulis).

---

## 6. Rekomendasi Upgrade Fitur & Panduan Langkah Implementasi

Bagian ini menjabarkan panduan teknis *step-by-step* untuk seluruh fitur yang tersisa di [docs/list.md](file:///c:/laragon/www/cek-ai/docs/list.md) (Kelompok 2–4) serta opsi evolusi arsitektur jangka panjang.

### 6.1 Kelompok 2 — Multi-Dokumen & Ekspansi Format

#### A. Batch Audit (Scan Banyak File Sekaligus)
- **File yang Dimodifikasi:** `src/lib.rs`, `src/main.rs`, `src/UI/index.html`, `src/UI/style.css`, `src/UI/app.js`.
- **Struct & Endpoint Baru:**
  - Di `src/lib.rs`: `pub struct BatchItemInput { pub filename: String, pub content: String, pub is_docx_base64: bool }`, `pub struct BatchAuditRequest { pub mode: Option<String>, pub files: Vec<BatchItemInput> }`, dan `pub struct BatchAuditSummary { pub filename: String, pub result: AuditResult }`.
  - Di `src/main.rs`: Endpoint `POST /api/audit-batch` yang memproses array berkas secara berurutan (atau paralel via `std::thread::scope`) dan mengembalikan `Vec<BatchAuditSummary>`.
- **Langkah UI:** Tambahkan atribut `multiple` pada `<input type="file" id="fileInput" multiple>`, tangkap `e.dataTransfer.files` bila `length > 1`, dan tampilkan modal/tabel perbandingan (Nama File, Kata, AI %, Burstiness, Editing Time, Watermark/HG) dengan aksi klik baris untuk memuat detail dokumen ke panel editor & inspektor.

#### B. Dukungan File `.pdf` & `.md`
- **File yang Dimodifikasi:** `Cargo.toml`, `src/lib.rs`, `src/main.rs`, `src/UI/index.html`, `src/UI/app.js`.
- **Dependensi & Fungsi Baru:**
  - Untuk `.md` (*Markdown*): Tidak butuh crate baru! Tambahkan fungsi `strip_markdown_syntax(raw: &str) -> String` di `src/lib.rs` untuk membersihkan heading `#`, kode `` ```...``` ``, sintaks tautan `[teks](url)` $\rightarrow$ `teks`, serta tabel Markdown sebelum masuk ke analisis stilometri (sementara SHA-256 tetap dihitung dari *raw bytes* `.md`).
  - Untuk `.pdf`: Tambahkan crate ringan pure-Rust seperti `pdf-extract` atau `lopdf` di `Cargo.toml`, lalu buat fungsi `pub fn extract_pdf_text(bytes: &[u8]) -> Result<String, Box<dyn std::error::Error>>` di `src/lib.rs`.
  - Perluas `AuditRequest` dengan field `pub file_type: Option<String>` (`"txt" | "md" | "docx" | "pdf"`) agar tetap *backward-compatible* dengan `is_docx_base64`, serta perbarui `accept=".docx,.txt,.md,.pdf"` di `index.html`.

#### C. Local Similarity / Plagiarism Diff
- **File yang Dimodifikasi:** `src/lib.rs`, `src/main.rs`, `src/UI/index.html`, `src/UI/app.js`.
- **Algoritma & Endpoint Baru:**
  - Di `src/lib.rs`: Implementasikan fungsi `pub fn compare_documents(doc_a: &str, doc_b: &str) -> SimilarityResult` berbasis *word 5-gram shingling* + **Jaccard Similarity** dan pemetaan pasangan kalimat mirip (*Cosine/Dice* di atas ambang `>= 0.65`), tanpa dependensi tambahan.
  - Di `src/main.rs`: Tambahkan endpoint `POST /api/compare`.
  - Di UI: Tambahkan tab/drawer **Bandingkan 2 File** untuk menampilkan persentase kemiripan global dan daftar kalimat yang tumpang tindih antar-dokumen.

---

### 6.2 Kelompok 3 — Visualisasi & Analisis Lanjutan

#### A. Grafik Ritme & *Style Drift* (SVG Sparkline)
- **File yang Dimodifikasi:** `src/lib.rs`, `src/UI/index.html`, `src/UI/style.css`, `src/UI/app.js`.
- **Struct & Logika Baru:**
  - Di `src/lib.rs`: Tambahkan `pub struct ChunkDrift { pub chunk_index: usize, pub word_start: usize, pub word_end: usize, pub ai_probability: f64 }` dan field `pub style_drift: Vec<ChunkDrift>` pada `AuditResult`.
  - Bagi teks panjang ($\ge 240$ kata) menjadi jendela geser 120–150 kata (overlap 50%) dan jalankan fungsi skor internal pada tiap segmen (*Frankenstein document detector*).
  - Di UI (`#tab-overview`): Render grafik garis `<svg>` murni (tanpa Chart.js) dengan garis ambang putus-putus pada `50%` dan titik warna merah pada segmen yang melonjak tiba-tiba.

#### B. Top Frasa Berulang (N-Gram) & Detektor Kalimat Pasif
- **File yang Dimodifikasi:** `src/lib.rs`, `src/UI/index.html`, `src/UI/app.js`.
- **Struct & Logika Baru:**
  - Di `src/lib.rs`: Tambahkan `pub struct NgramHit { pub phrase: String, pub count: usize }`, `pub top_ngrams: Vec<NgramHit>` (top 10 bigram/trigram non-stopword yang muncul $\ge 3\times$), serta `pub passive_ratio: f64` (persentase kata berimbuhan pasif `di-` / `ter-` menggunakan daftar pengecualian kata depan `di` terpisah dan kata dasar seperti `diri`, `terima`, `terbang`).
  - Penting: Jadikan metrik ini **informatif pada tab Ringkasan** terlebih dahulu (jangan langsung mengubah bobot `ai_score`) agar kalibrasi akurasi `95,83%` tetap terjaga.

---

### 6.3 Kelompok 4 — Workflow Revisi & Kustomisasi

#### A. Snapshot & *Before-After Score Diff*
- **File yang Dimodifikasi:** `src/UI/index.html`, `src/UI/style.css`, `src/UI/app.js` (*murni frontend, nol perubahan backend*).
- **Langkah Implementasi:**
  - Tambahkan variabel state `let baselineSnapshot = null;` di `app.js` dan tombol **"Kunci Baseline"** (atau otomatis tersimpan saat file pertama kali diunggah).
  - Setiap kali pengguna menyunting kalimat di editor dan menekan *Jalankan Audit*, hitung `delta = data.ai_probability - baselineSnapshot.ai_probability` lalu tampilkan lencana *diff* di samping skor utama (mis. `AI: 64.2% → 28.5% (-35.7%)`).

#### B. Custom Kamus Lokal (`rules.json`)
- **File yang Dimodifikasi:** `src/lib.rs`, `src/main.rs`.
- **Struct & Logika Baru:**
  - Di `src/lib.rs`: Definisikan:
    ```rust
    #[derive(Deserialize, Default, Clone)]
    pub struct CustomRules {
        pub extra_ai_patterns: Vec<String>,
        pub whitelist_terms: Vec<String>,
        pub extra_human_markers: Vec<String>,
    }
    ```
  - Tambahkan fungsi `pub fn load_custom_rules(path: &Path) -> CustomRules` yang membaca `rules.json` dari direktori kerja saat startup (gagal senyap ke `Default::default()` bila file tidak ada).
  - Saat menghitung `ai_phrase_hits` atau `abstract_nom_count`, abaikan kata/frasa yang terdaftar di `whitelist_terms` (mis. istilah teknis kantor atau istilah fantasi novel).

#### C. Riwayat Audit Lokal (`localStorage`)
- **File yang Dimodifikasi:** `src/UI/index.html`, `src/UI/style.css`, `src/UI/app.js` (*murni frontend*).
- **Langkah Implementasi:**
  - Simpan ringkasan maksimal 10 audit terakhir di `localStorage` dengan kunci `cek_ai_history_v1` (hanya menyimpan `{ label, mode, sha256_prefix, ai_probability, total_words, timestamp }`—bukan teks penuh agar ringan dan menjaga privasi).
  - Tampilkan daftar riwayat ringkas pada popover atau bagian bawah tab **Ringkasan** lengkap dengan tombol *"Hapus Riwayat"*.

---

### 6.4 Opsi Peningkatan Jangka Panjang (Arsitektur *Hybrid Optional ML*)
Apabila di masa depan dibutuhkan deteksi lebih dalam untuk kasus **Stealth AI fiksi yang sangat halus** (zona abu-abu `45%–55%` seperti `ST-AI-01` di `47,2%`):
- Tambahkan *Cargo feature flag* opsional (`[features] ml = ["dep:ort"]`) agar build default tetap **ringan dan tanpa dependensi ML**.
- Gunakan model *quantized* ONNX kecil (mis. IndoBERT-tiny / FastText subword classifier $< 25\text{ MB}$) **hanya sebagai tahap kedua (*second-stage tie-breaker*)** ketika skor statistik berada di rentang `42%–58%` tanpa temuan forensik watermark/homoglyph.

---

### 6.5 Urutan Pengerjaan Aman (*Safe Rollout Order*) & Aturan Penjaga Regresi
Untuk menjaga stabilitas aplikasi dan mempertahankan akurasi terkalibrasi **95,83% (0 False Positive)** di setiap perubahan:

1. **Tahap 1 — Fitur *Frontend-Only* (Risiko Regresi Engine = 0%):**
   - Implementasikan **Snapshot & Score Diff** (4A) dan **Riwayat Audit Lokal `localStorage`** (4C).
2. **Tahap 2 — Fitur *Read-Only* / Analitik Non-Destruktif:**
   - Implementasikan **Top N-Gram & Rasio Pasif** (3B) dan **Grafik Style Drift SVG** (3A) sebagai field tambahan di `AuditResult` tanpa mengubah formula `ai_score`.
3. **Tahap 3 — Ekspansi Input & Multi-Dokumen:**
   - Implementasikan **Dukungan `.md` & `.pdf`** (2B), **Batch Audit** (2A), lalu **Local Similarity Diff** (2C).
4. **Tahap 4 — Kustomisasi Aturan & Kalibrasi Lanjutan:**
   - Implementasikan **`rules.json`** (4B) dengan nilai *default* kosong agar pengujian standar tidak berubah, baru kemudian eksperimen *hybrid ML* opsional.

**Aturan Wajib Verifikasi Setiap Perubahan:**
1. Jalankan `cargo test -- --nocapture --test-threads=1` — pastikan seluruh 3 test lulus, **Overall Accuracy $\ge 95{,}83\%$**, **False Positive $= 0$**, dan seluruh `EC-1`–`EC-7` serta uji NIST SHA-256 / OOXML *round-trip* tetap hijau.
2. Jalankan `cargo build --release` — pastikan kompilasi biner rilis bersih dari *error* maupun *warning*.
3. Setiap penambahan fitur pada `AuditResult` wajib menjaga kompatibilitas JSON (hanya menambah field baru, tidak mengubah nama field lama yang dikonsumsi `src/UI/app.js`).
