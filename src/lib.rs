use quick_xml::events::Event;
use quick_xml::reader::Reader;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Cursor, Read, Write};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub const HOMOGLYPHS: &[(char, &str, &str, &str)] = &[
    // Sirilik (Cyrillic)
    ('\u{0430}', "U+0430", "Sirilik", "a"),
    ('\u{0410}', "U+0410", "Sirilik", "A"),
    ('\u{0435}', "U+0435", "Sirilik", "e"),
    ('\u{0415}', "U+0415", "Sirilik", "E"),
    ('\u{043E}', "U+043E", "Sirilik", "o"),
    ('\u{041E}', "U+041E", "Sirilik", "O"),
    ('\u{0440}', "U+0440", "Sirilik", "p"),
    ('\u{0420}', "U+0420", "Sirilik", "P"),
    ('\u{0441}', "U+0441", "Sirilik", "c"),
    ('\u{0421}', "U+0421", "Sirilik", "C"),
    ('\u{0443}', "U+0443", "Sirilik", "y"),
    ('\u{0445}', "U+0445", "Sirilik", "x"),
    ('\u{0425}', "U+0425", "Sirilik", "X"),
    ('\u{0456}', "U+0456", "Sirilik", "i"),
    ('\u{0406}', "U+0406", "Sirilik", "I"),
    ('\u{0458}', "U+0458", "Sirilik", "j"),
    ('\u{0455}', "U+0455", "Sirilik", "s"),
    ('\u{0422}', "U+0422", "Sirilik", "T"),
    ('\u{041C}', "U+041C", "Sirilik", "M"),
    ('\u{041D}', "U+041D", "Sirilik", "H"),
    ('\u{041A}', "U+041A", "Sirilik", "K"),
    ('\u{0412}', "U+0412", "Sirilik", "B"),
    // Yunani (Greek)
    ('\u{03B1}', "U+03B1", "Yunani", "a"),
    ('\u{03BF}', "U+03BF", "Yunani", "o"),
    ('\u{03BD}', "U+03BD", "Yunani", "v"),
    ('\u{03C1}', "U+03C1", "Yunani", "p"),
    ('\u{0391}', "U+0391", "Yunani", "A"),
    ('\u{0392}', "U+0392", "Yunani", "B"),
    ('\u{0395}', "U+0395", "Yunani", "E"),
    ('\u{0397}', "U+0397", "Yunani", "H"),
    ('\u{0399}', "U+0399", "Yunani", "I"),
    ('\u{039A}', "U+039A", "Yunani", "K"),
    ('\u{039C}', "U+039C", "Yunani", "M"),
    ('\u{039D}', "U+039D", "Yunani", "N"),
    ('\u{039F}', "U+039F", "Yunani", "O"),
    ('\u{03A1}', "U+03A1", "Yunani", "P"),
    ('\u{03A4}', "U+03A4", "Yunani", "T"),
    ('\u{03A7}', "U+03A7", "Yunani", "X"),
];

fn token_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[\p{L}\p{N}]+").unwrap())
}

fn word_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[\p{L}\p{N}]+(?:['-][\p{L}\p{N}]+)*").unwrap())
}

fn num_dot_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\d\.\d").unwrap())
}

fn abbrev_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:prof|dr|ir|drs|dra|hj|ny|tn|bpk|sdr|dkk|dsb|dll|dst|hlm|hal|cet|ed|no|vol|uu|pp|pt|cv|tbk|rp|mis|lih|vs|kab|kec|kel|jl|jln|st|mt|sh|se|sp|skm|apt)\."
        )
        .unwrap()
    })
}

fn multi_abbrev_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\b(?:et\s+al\.|[a-z]{1,3}\.[a-z]{1,4}\.|[A-Z]\.)").unwrap())
}

fn sentence_split_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"([^.!?\n]+[.!?]+(?:["')\]»]|”|’)*|[^\n]+)"#).unwrap())
}

fn human_slang_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:nggak|enggak|gak|ga|banget|bgt|sih|deh|dong|kok|nih|tuh|yah|jir|anjir|wkwk\w*|kocak|ampe|kayak|keknya|mending|gue|gua|lu|lo|doang|bodo\s+amat)\b"
        )
        .unwrap()
    })
}

fn cite_anchor_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:\b(?:dkk|et\s+al)\.|\bhlm\.\s*\d+|\(\s*[A-Z][a-zA-Z\s,&.-]*\b(?:19|20)\d{2}[a-z]?\s*(?:,\s*hlm\.\s*\d+)?\s*\)|\b[A-Z][a-zA-Z]+\s+(?:dan|&)\s+[A-Z][a-zA-Z]+\s*\(\s*(?:19|20)\d{2}\s*\))"
        )
        .unwrap()
    })
}

fn legal_anchor_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:Pasal\s+\d+|Undang-Undang\s+Nomor\s+\d+|UU\s+(?:No\.|Nomor)\s*\d+|Peraturan\s+(?:Pemerintah|Menteri|Presiden|OJK|BI)|juncto|\ba\s+quo\b|ISO\s+\d+)"
        )
        .unwrap()
    })
}

fn quant_anchor_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:(?:^|[\s(=<>-])(?:-?\d+[.,]\d+)\b|\b(?:p\s*[=<]\s*0[.,]\d+|PR\s*=\s*\d|OR\s*=\s*\d|chi-square|regresi\s+data\s+panel|fixed\s+effect|random\s+effect|uji\s+hausman|uji\s+chow|anova|persentil\s+ke-\d+|koefisien\s+regresi))"
        )
        .unwrap()
    })
}

fn method_anchor_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:\b\d+\s+(?:responden|sampel|bank|simpul|utas|subjek|partisipan|pasien|informan|perusahaan|kabupaten)\b|\b(?:19|20)\d{2}\s*-\s*(?:19|20)\d{2}\b|\b(?:Januari|Februari|Maret|April|Mei|Juni|Juli|Agustus|September|Oktober|November|Desember)\s+(?:hingga|sampai|-)\s+(?:Januari|Februari|Maret|April|Mei|Juni|Juli|Agustus|September|Oktober|November|Desember)\s+(?:19|20)\d{2}\b|\b\d+\s*x\s*\d+\s*jam\b)"
        )
        .unwrap()
    })
}

fn normative_academic_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:perlu|harus|dituntut|sangat\s+penting|sangat\s+diperlukan|sangat\s+bergantung|menjadi\s+kunci|menjadi\s+fondasi|solusi\s+sementara|masa\s+depan|berkelanjutan|komprehensif|optimalisasi|ekosistem|strategis)\b"
        )
        .unwrap()
    })
}

#[derive(Deserialize)]
pub struct AuditRequest {
    pub content: String,
    pub is_docx_base64: bool,
    pub mode: Option<String>,
}

#[derive(Deserialize)]
pub struct ExportDocxRequest {
    pub content: String,
    pub filename: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct DocxMetadata {
    pub creator: Option<String>,
    pub last_modified_by: Option<String>,
    pub created_at: Option<String>,
    pub modified_at: Option<String>,
    pub revision: Option<String>,
    pub total_time_minutes: Option<u64>,
    pub application: Option<String>,
    pub editing_verdict: String, // "NORMAL", "SUSPICIOUS", "ANOMALY", "UNKNOWN"
    pub editing_note: String,
}

#[derive(Serialize, Debug)]
pub struct WatermarkHit {
    pub name: String,
    pub code: String,
    pub count: usize,
    pub severity: String,
}

#[derive(Serialize, Debug)]
pub struct HomoglyphHit {
    pub char_str: String,
    pub code: String,
    pub script: String,
    pub looks_like: String,
    pub count: usize,
}

#[derive(Serialize, Debug)]
pub struct SentenceAnnotation {
    pub text: String,
    pub status: String, // "human", "suspect", "ai", "watermark", "homoglyph"
    pub reason: String,
}

#[derive(Serialize, Debug)]
pub struct AuditResult {
    pub mode: String,
    pub sha256_hash: String,
    pub byte_size: usize,
    pub audit_timestamp: String,
    pub total_words: usize,
    pub total_sentences: usize,
    pub avg_sentence_len: f64,
    pub burstiness: f64,
    pub ttr: f64,
    pub ai_phrase_hits: usize,
    pub human_slang_hits: usize,
    pub watermark_count: usize,
    pub watermarks: Vec<WatermarkHit>,
    pub homoglyph_count: usize,
    pub homoglyphs: Vec<HomoglyphHit>,
    pub metadata: Option<DocxMetadata>,
    pub ai_probability: f64,
    pub sentences: Vec<SentenceAnnotation>,
    pub extracted_text: Option<String>,
}

/// Menghitung hash kriptografi SHA-256 standar (FIPS 180-4) dalam Rust murni tanpa dependensi eksternal.
/// Menghasilkan string heksadesimal huruf kecil sepanjang 64 karakter.
pub fn compute_sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (data.len() as u64) * 8;
    let mut padded = Vec::with_capacity(((data.len() + 9 + 63) / 64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0x00);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut hex = String::with_capacity(64);
    for word in h {
        use std::fmt::Write as FmtWrite;
        let _ = write!(&mut hex, "{:08x}", word);
    }
    hex
}

/// Menghasilkan timestamp ISO-8601 UTC saat ini tanpa dependensi crate eksternal.
pub fn current_utc_iso8601() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;

    // Algoritma konversi hari kalender Gregorian (Howard Hinnant)
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hour, minute, second
    )
}

fn escape_xml_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' => out.push_str("    "),
            // Saring karakter kontrol yang tidak valid dalam spesifikasi XML 1.0
            c if (c as u32) < 0x20 && c != '\n' && c != '\r' => {}
            _ => out.push(c),
        }
    }
    out
}

/// Membangun dokumen OOXML `.docx` yang valid dari teks UTF-8 menggunakan `zip::ZipWriter`.
pub fn build_docx_bytes(text: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let buf = Cursor::new(Vec::new());
    let mut zip = ZipWriter::new(buf);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>"#;

    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;

    let doc_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;

    let styles_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:docDefaults>
    <w:rPrDefault>
      <w:rPr>
        <w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:cs="Calibri"/>
        <w:sz w:val="22"/>
        <w:szCs w:val="22"/>
        <w:lang w:val="id-ID"/>
      </w:rPr>
    </w:rPrDefault>
    <w:pPrDefault>
      <w:pPr>
        <w:spacing w:after="160" w:line="276" w:lineRule="auto"/>
      </w:pPr>
    </w:pPrDefault>
  </w:docDefaults>
</w:styles>"#;

    let normalized_newlines = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut body_xml = String::with_capacity(normalized_newlines.len() + 512);
    body_xml.push_str(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>"#,
    );

    for line in normalized_newlines.split('\n') {
        if line.is_empty() {
            body_xml.push_str("\n    <w:p/>");
        } else {
            let escaped = escape_xml_text(line);
            body_xml.push_str("\n    <w:p><w:r><w:t xml:space=\"preserve\">");
            body_xml.push_str(&escaped);
            body_xml.push_str("</w:t></w:r></w:p>");
        }
    }

    body_xml.push_str(
        r#"
    <w:sectPr>
      <w:pgSz w:w="11906" w:h="16838"/>
      <w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="708" w:footer="708" w:gutter="0"/>
    </w:sectPr>
  </w:body>
</w:document>"#,
    );

    zip.start_file("[Content_Types].xml", options)?;
    zip.write_all(content_types.as_bytes())?;

    zip.start_file("_rels/.rels", options)?;
    zip.write_all(root_rels.as_bytes())?;

    zip.start_file("word/_rels/document.xml.rels", options)?;
    zip.write_all(doc_rels.as_bytes())?;

    zip.start_file("word/styles.xml", options)?;
    zip.write_all(styles_xml.as_bytes())?;

    zip.start_file("word/document.xml", options)?;
    zip.write_all(body_xml.as_bytes())?;

    let cursor = zip.finish()?;
    Ok(cursor.into_inner())
}

pub fn decode_base64(input: &str) -> Result<Vec<u8>, &'static str> {
    let table = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0;

    for &b in input.as_bytes() {
        if b == b'=' || b == b'\n' || b == b'\r' {
            continue;
        }
        let val = table.iter().position(|&c| c == b).ok_or("Invalid base64")? as u32;
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Ok(out)
}

pub fn extract_xml_fields(xml: &str, targets: &[&str]) -> HashMap<String, String> {
    let mut reader = Reader::from_str(xml);
    let mut fields: HashMap<String, String> = HashMap::new();
    let mut current_tag: Option<String> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                let local = String::from_utf8_lossy(e.local_name().as_ref()).to_string();
                if targets.contains(&local.as_str()) {
                    current_tag = Some(local);
                } else {
                    current_tag = None;
                }
            }
            Ok(Event::Text(e)) => {
                if let Some(ref tag) = current_tag {
                    if let Ok(txt) = e.unescape() {
                        fields.entry(tag.clone()).or_default().push_str(&txt);
                    }
                }
            }
            Ok(Event::End(_)) => {
                current_tag = None;
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }

    fields
        .into_iter()
        .filter_map(|(k, v)| {
            let trimmed = v.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some((k, trimmed))
            }
        })
        .collect()
}

pub fn extract_docx_data(bytes: &[u8]) -> Result<(String, DocxMetadata), Box<dyn std::error::Error>> {
    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor)?;

    let xml_content = {
        let mut xml_file = archive.by_name("word/document.xml")?;
        let mut content = String::new();
        xml_file.read_to_string(&mut content)?;
        content
    };

    let mut reader = Reader::from_str(&xml_content);
    let mut full_text = String::new();
    let mut in_text_tag = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref e)) => {
                if e.name().as_ref() == b"w:t" {
                    in_text_tag = true;
                }
            }
            Ok(Event::Text(e)) => {
                if in_text_tag {
                    full_text.push_str(&e.unescape()?);
                }
            }
            Ok(Event::End(ref e)) => match e.name().as_ref() {
                b"w:t" => in_text_tag = false,
                b"w:p" => full_text.push('\n'),
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(e) => return Err(Box::new(e)),
            _ => {}
        }
    }

    let core_fields = {
        if let Ok(mut f) = archive.by_name("docProps/core.xml") {
            let mut s = String::new();
            let _ = f.read_to_string(&mut s);
            extract_xml_fields(
                &s,
                &["creator", "lastModifiedBy", "revision", "created", "modified"],
            )
        } else {
            HashMap::new()
        }
    };

    let app_fields = {
        if let Ok(mut f) = archive.by_name("docProps/app.xml") {
            let mut s = String::new();
            let _ = f.read_to_string(&mut s);
            extract_xml_fields(&s, &["TotalTime", "Application"])
        } else {
            HashMap::new()
        }
    };

    let total_time_minutes = app_fields
        .get("TotalTime")
        .and_then(|v| v.parse::<u64>().ok());

    let metadata = DocxMetadata {
        creator: core_fields.get("creator").cloned(),
        last_modified_by: core_fields.get("lastModifiedBy").cloned(),
        created_at: core_fields.get("created").cloned(),
        modified_at: core_fields.get("modified").cloned(),
        revision: core_fields.get("revision").cloned(),
        total_time_minutes,
        application: app_fields.get("Application").cloned(),
        editing_verdict: "UNKNOWN".to_string(),
        editing_note: String::new(),
    };

    Ok((full_text, metadata))
}

pub fn evaluate_metadata(meta: &mut DocxMetadata, total_words: usize) {
    match meta.total_time_minutes {
        Some(mins) if total_words >= 250 => {
            if mins == 0 {
                meta.editing_verdict = "ANOMALY".to_string();
                meta.editing_note = format!(
                    "Waktu edit 0 menit untuk {} kata — indikasi kuat copy-paste atau hasil ekspor otomatis.",
                    total_words
                );
            } else {
                let wpm = total_words as f64 / mins as f64;
                if wpm > 85.0 {
                    meta.editing_verdict = "ANOMALY".to_string();
                    meta.editing_note = format!(
                        "Kecepatan ketik tidak wajar ({:.0} kata/menit; {} menit untuk {} kata) — indikasi copy-paste massal.",
                        wpm, mins, total_words
                    );
                } else if wpm > 50.0 {
                    meta.editing_verdict = "SUSPICIOUS".to_string();
                    meta.editing_note = format!(
                        "Durasi edit sangat singkat ({:.0} kata/menit; {} menit untuk {} kata).",
                        wpm, mins, total_words
                    );
                } else {
                    meta.editing_verdict = "NORMAL".to_string();
                    meta.editing_note = format!(
                        "Durasi pengerjaan wajar ({} menit, rata-rata {:.1} kata/menit).",
                        mins, wpm
                    );
                }
            }
        }
        Some(mins) => {
            meta.editing_verdict = "NORMAL".to_string();
            meta.editing_note = format!(
                "Dokumen singkat ({} kata, total waktu edit {} menit).",
                total_words, mins
            );
        }
        None => {
            meta.editing_verdict = "UNKNOWN".to_string();
            meta.editing_note =
                "Total waktu edit tidak tercatat di app.xml (umum pada file ekspor Google Docs atau converter)."
                    .to_string();
        }
    }
}

fn is_emoji_like(c: char) -> bool {
    let u = c as u32;
    (0x1F000..=0x1FAFF).contains(&u) || (0x2600..=0x27BF).contains(&u) || u == 0xFE0F
}

fn count_non_emoji_zwj(text: &str) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut cnt = 0;
    for (i, &c) in chars.iter().enumerate() {
        if c == '\u{200D}' {
            let prev_emoji = i > 0 && is_emoji_like(chars[i - 1]);
            let next_emoji = i + 1 < chars.len() && is_emoji_like(chars[i + 1]);
            if !(prev_emoji || next_emoji) {
                cnt += 1;
            }
        }
    }
    cnt
}

pub fn scan_watermarks(text: &str) -> (usize, Vec<WatermarkHit>) {
    let text_no_bom = text.strip_prefix('\u{FEFF}').unwrap_or(text);

    let checks: Vec<(char, &str, &str, &str)> = vec![
        ('\u{200B}', "Zero-Width Space", "U+200B", "HIGH"),
        ('\u{200C}', "Zero-Width Non-Joiner", "U+200C", "HIGH"),
        ('\u{200D}', "Zero-Width Joiner", "U+200D", "HIGH"),
        ('\u{2060}', "Word Joiner (Invisible)", "U+2060", "HIGH"),
        ('\u{FEFF}', "Zero-Width No-Break (Mid-Text)", "U+FEFF", "HIGH"),
        ('\u{202F}', "Narrow No-Break Space (LLM)", "U+202F", "HIGH"),
        ('\u{00AD}', "Soft Hyphen (PDF/Typeset)", "U+00AD", "MEDIUM"),
        ('\u{00A0}', "Non-Breaking Space", "U+00A0", "MEDIUM"),
        ('\u{2014}', "Em-Dash Typography (—)", "U+2014", "LOW"),
        ('\u{2013}', "En-Dash Typography (–)", "U+2013", "LOW"),
        ('\u{201C}', "Kutip Lengkung Buka (“)", "U+201C", "LOW"),
        ('\u{201D}', "Kutip Lengkung Tutup (”)", "U+201D", "LOW"),
    ];

    let mut hits = Vec::new();
    let mut total_invisible_high = 0;

    for (ch, name, code, sev) in checks {
        let count = if ch == '\u{200D}' {
            count_non_emoji_zwj(text_no_bom)
        } else {
            text_no_bom.chars().filter(|&c| c == ch).count()
        };

        if count > 0 {
            if sev == "HIGH" {
                total_invisible_high += count;
            }
            hits.push(WatermarkHit {
                name: name.to_string(),
                code: code.to_string(),
                count,
                severity: sev.to_string(),
            });
        }
    }

    (total_invisible_high, hits)
}

fn lookup_homoglyph(c: char) -> Option<(&'static str, &'static str, &'static str)> {
    for &(ch, code, script, looks_like) in HOMOGLYPHS {
        if ch == c {
            return Some((code, script, looks_like));
        }
    }
    None
}

pub fn scan_homoglyphs(text: &str) -> (usize, Vec<HomoglyphHit>) {
    let mut counts_per_char: HashMap<char, usize> = HashMap::new();

    let cleaned_zw: String = text
        .chars()
        .filter(|&c| {
            !matches!(
                c,
                '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{2060}' | '\u{FEFF}' | '\u{00AD}'
            )
        })
        .collect();

    for m in token_regex().find_iter(&cleaned_zw) {
        let tok = m.as_str();
        if !tok.chars().any(|c| c.is_ascii_alphabetic()) {
            continue;
        }
        for c in tok.chars() {
            if lookup_homoglyph(c).is_some() {
                *counts_per_char.entry(c).or_insert(0) += 1;
            }
        }
    }

    let mut hits = Vec::new();
    let mut total = 0;

    for &(ch, code, script, looks_like) in HOMOGLYPHS {
        if let Some(&count) = counts_per_char.get(&ch) {
            if count > 0 {
                total += count;
                hits.push(HomoglyphHit {
                    char_str: ch.to_string(),
                    code: code.to_string(),
                    script: script.to_string(),
                    looks_like: looks_like.to_string(),
                    count,
                });
            }
        }
    }

    (total, hits)
}

pub fn has_invisible_char(s: &str) -> bool {
    let has_basic_high = s.chars().any(|c| {
        matches!(
            c,
            '\u{200B}' | '\u{200C}' | '\u{2060}' | '\u{FEFF}' | '\u{202F}'
        )
    });
    has_basic_high || count_non_emoji_zwj(s) > 0
}

pub fn find_sentence_homoglyphs(s: &str) -> Vec<String> {
    let (_, hits) = scan_homoglyphs(s);
    hits.into_iter()
        .map(|h| format!("'{}' ({} {}, mirip '{}')", h.char_str, h.script, h.code, h.looks_like))
        .collect()
}

pub fn normalize_for_analysis(raw: &str) -> String {
    let no_bom = raw.strip_prefix('\u{FEFF}').unwrap_or(raw);
    let mut stage1 = String::with_capacity(no_bom.len());

    for c in no_bom.chars() {
        match c {
            '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{2060}' | '\u{FEFF}' | '\u{00AD}' => {}
            '\u{202F}' | '\u{00A0}' => stage1.push(' '),
            '\u{201C}' | '\u{201D}' | '«' | '»' => stage1.push('"'),
            '\u{2018}' | '\u{2019}' => stage1.push('\''),
            '\u{2014}' | '\u{2013}' => {
                stage1.push(' ');
                stage1.push('-');
                stage1.push(' ');
            }
            '\u{2026}' => stage1.push_str("..."),
            _ => stage1.push(c),
        }
    }

    let mut out = String::with_capacity(stage1.len());
    let mut last_idx = 0;

    for m in token_regex().find_iter(&stage1) {
        out.push_str(&stage1[last_idx..m.start()]);
        let tok = m.as_str();
        if tok.chars().any(|c| c.is_ascii_alphabetic()) {
            for c in tok.chars() {
                if let Some((_, _, latin)) = lookup_homoglyph(c) {
                    out.push_str(latin);
                } else {
                    out.push(c);
                }
            }
        } else {
            out.push_str(tok);
        }
        last_idx = m.end();
    }
    out.push_str(&stage1[last_idx..]);
    out
}

fn split_sentences_preserving_slices(text: &str) -> Vec<&str> {
    let mut masked = text.as_bytes().to_vec();

    for m in num_dot_regex().find_iter(text) {
        let dot_pos = m.start() + 1;
        if masked.get(dot_pos) == Some(&b'.') {
            masked[dot_pos] = b'\x1F';
        }
    }

    for m in abbrev_regex().find_iter(text) {
        let dot_pos = m.end() - 1;
        if masked.get(dot_pos) == Some(&b'.') {
            masked[dot_pos] = b'\x1F';
        }
    }

    for m in multi_abbrev_regex().find_iter(text) {
        for idx in m.start()..m.end() {
            if masked[idx] == b'.' {
                masked[idx] = b'\x1F';
            }
        }
    }

    let masked_str = std::str::from_utf8(&masked).unwrap_or(text);

    sentence_split_regex()
        .find_iter(masked_str)
        .map(|m| text[m.start()..m.end()].trim())
        .filter(|s| !s.is_empty())
        .collect()
}

fn compute_mattr_50(words: &[String]) -> f64 {
    let n = words.len();
    if n == 0 {
        return 0.0;
    }
    let window = 50usize;
    if n <= window {
        let mut uniq: HashMap<&str, usize> = HashMap::new();
        for w in words {
            *uniq.entry(w.as_str()).or_insert(0) += 1;
        }
        return uniq.len() as f64 / n as f64;
    }

    let mut freq: HashMap<&str, usize> = HashMap::with_capacity(window);
    for w in &words[..window] {
        *freq.entry(w.as_str()).or_insert(0) += 1;
    }

    let num_windows = n - window + 1;
    let mut sum_ratios = freq.len() as f64 / window as f64;

    for i in window..n {
        let outgoing = words[i - window].as_str();
        if let Some(cnt) = freq.get_mut(outgoing) {
            *cnt -= 1;
            if *cnt == 0 {
                freq.remove(outgoing);
            }
        }
        let incoming = words[i].as_str();
        *freq.entry(incoming).or_insert(0) += 1;
        sum_ratios += freq.len() as f64 / window as f64;
    }

    sum_ratios / num_windows as f64
}

fn is_abstract_nominalization(word: &str) -> bool {
    let stem = word
        .strip_suffix("nya")
        .or_else(|| word.strip_suffix("mu"))
        .or_else(|| word.strip_suffix("ku"))
        .unwrap_or(word);

    if stem.len() < 8 {
        return false;
    }

    const CONCRETE_EXCEPTIONS: &[&str] = &[
        "kemudian", "kelihatan", "kedengaran", "belakangan", "semalaman", "jalanan",
        "halaman", "makanan", "minuman", "pakaian", "ruangan", "lapangan", "jembatan",
        "bangunan", "kuningan", "perairan", "pegangan", "sandaran", "tumpukan",
        "gulungan", "potongan", "lingkaran", "bayangan", "genangan", "rintangan",
        "pelabuhan", "perkotaan", "pedesaan", "kepulauan", "kelurahan", "kecamatan",
    ];
    if CONCRETE_EXCEPTIONS.contains(&stem) {
        return false;
    }

    if stem.ends_with("isasi") || stem.ends_with("itas") {
        return true;
    }

    if stem.ends_with("an") {
        return stem.starts_with("peng")
            || stem.starts_with("peny")
            || stem.starts_with("pem")
            || stem.starts_with("per")
            || stem.starts_with("pel")
            || stem.starts_with("pe")
            || stem.starts_with("ke");
    }

    false
}

fn is_formal_circumfix_verb(word: &str) -> bool {
    let stem = word.strip_suffix("nya").unwrap_or(word);
    if stem.len() < 8 {
        return false;
    }
    let has_prefix = stem.starts_with("meng")
        || stem.starts_with("meny")
        || stem.starts_with("mem")
        || stem.starts_with("mer")
        || stem.starts_with("mel")
        || stem.starts_with("me")
        || stem.starts_with("di");
    let has_suffix = stem.ends_with("kan") || stem.ends_with("i");
    has_prefix && has_suffix
}

fn count_academic_empirical_anchors(norm_text: &str) -> (usize, usize) {
    let c1 = cite_anchor_regex().find_iter(norm_text).count();
    let c2 = legal_anchor_regex().find_iter(norm_text).count();
    let c3 = quant_anchor_regex().find_iter(norm_text).count();
    let c4 = method_anchor_regex().find_iter(norm_text).count();

    let categories = [c1, c2, c3, c4].iter().filter(|&&c| c > 0).count();
    let total_hits = c1 + c2 + c3 + c4;
    (categories, total_hits)
}

pub fn analyze_text(
    text: &str,
    extracted_text: Option<String>,
    mode: &str,
    metadata: Option<DocxMetadata>,
) -> AuditResult {
    analyze_text_with_raw_bytes(text, extracted_text, mode, metadata, None)
}

pub fn analyze_text_with_raw_bytes(
    text: &str,
    extracted_text: Option<String>,
    mode: &str,
    mut metadata: Option<DocxMetadata>,
    raw_bytes: Option<&[u8]>,
) -> AuditResult {
    let source_bytes = raw_bytes.unwrap_or_else(|| text.as_bytes());
    let sha256_hash = compute_sha256_hex(source_bytes);
    let byte_size = source_bytes.len();
    let audit_timestamp = current_utc_iso8601();

    let is_academic = mode == "akademik";

    // Jalur 1: Pemindaian Forensik pada Teks Mentah
    let (watermark_count, watermarks) = scan_watermarks(text);
    let (homoglyph_count, homoglyphs) = scan_homoglyphs(text);
    let em_dash_count = text.chars().filter(|&c| c == '\u{2014}').count();

    // Pemecahan kalimat menjaga slice asli sekaligus memproteksi singkatan, desimal & kutip penutup
    let raw_sentences = split_sentences_preserving_slices(text);

    // Jalur 2: Tokenisasi Kata & Analisis pada Teks Ternormalisasi
    let norm_full_text = normalize_for_analysis(text);
    let lower_norm_text = norm_full_text.to_lowercase();

    let mut sentence_lengths = Vec::new();
    let mut sentence_word_counts = Vec::new();
    let mut norm_sentences = Vec::with_capacity(raw_sentences.len());
    let mut all_words = Vec::new();

    for &s in &raw_sentences {
        let norm_s = normalize_for_analysis(s);
        let words: Vec<String> = word_regex()
            .find_iter(&norm_s)
            .map(|m| m.as_str().to_lowercase())
            .collect();
        let w_len = words.len();
        sentence_word_counts.push(w_len);
        norm_sentences.push(norm_s);
        if !words.is_empty() {
            sentence_lengths.push(w_len as f64);
            all_words.extend(words);
        }
    }

    let total_words = all_words.len();
    let total_sentences = sentence_lengths.len();

    if let Some(ref mut meta) = metadata {
        evaluate_metadata(meta, total_words);
    }

    let avg_sentence_len = if total_sentences > 0 {
        sentence_lengths.iter().sum::<f64>() / total_sentences as f64
    } else {
        0.0
    };

    let variance = if total_sentences > 1 {
        sentence_lengths
            .iter()
            .map(|&len| (len - avg_sentence_len).powi(2))
            .sum::<f64>()
            / (total_sentences - 1) as f64
    } else {
        0.0
    };
    let burstiness = if avg_sentence_len > 0.0 {
        variance.sqrt() / avg_sentence_len
    } else {
        0.0
    };

    let trimmed_burstiness = if total_sentences >= 5 {
        let mut sorted = sentence_lengths.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let inner = &sorted[1..sorted.len() - 1];
        let inner_mean = inner.iter().sum::<f64>() / inner.len() as f64;
        if inner_mean > 0.0 && inner.len() > 1 {
            let inner_var = inner
                .iter()
                .map(|&l| (l - inner_mean).powi(2))
                .sum::<f64>()
                / (inner.len() - 1) as f64;
            inner_var.sqrt() / inner_mean
        } else {
            burstiness
        }
    } else {
        burstiness
    };
    let effective_burst = 0.65 * burstiness + 0.35 * trimmed_burstiness;

    // MATTR-50 menggantikan TTR mentah
    let ttr = compute_mattr_50(&all_words);

    let mild_puebi_connectors = [
        "selain itu",
        "namun demikian",
        "di sisi lain",
        "oleh karena itu",
        "dapat disimpulkan",
        "hal ini menunjukkan bahwa",
        "berdasarkan hal tersebut",
        "dalam konteks ini",
    ];

    let strong_ai_patterns = [
        "tidak hanya itu",
        "tak hanya itu",
        "secara keseluruhan",
        "penting untuk dicatat",
        "pada akhirnya,",
        "menariknya,",
        "sebagai hasilnya",
        "bukan sekadar",
        "berjalan beriringan",
        "menjadi kunci utama",
        "menjadi fondasi utama",
        "memegang peranan penting",
        "memegang peranan vital",
        "berperan krusial",
    ];

    let fiction_ai_patterns = [
        "seolah-olah",
        "jantung berpacu",
        "jantung berdegup kencang",
        "udara terasa mencekam",
        "waktu seakan berhenti",
        "hawa dingin menusuk",
        "menusuk tulang",
        "tatapan tajam yang menusuk",
        "tanpa sadar,",
        "namun, siapa sangka",
        "menjadi saksi bisu",
        "relung hati",
    ];

    let mild_hits: usize = mild_puebi_connectors
        .iter()
        .map(|p| lower_norm_text.matches(p).count())
        .sum();

    let strong_hits: usize = strong_ai_patterns
        .iter()
        .chain(if is_academic {
            [].iter()
        } else {
            fiction_ai_patterns.iter()
        })
        .map(|p| lower_norm_text.matches(p).count())
        .sum();

    let ai_phrase_hits = mild_hits + strong_hits;

    let active_ai_patterns: Vec<&str> = if is_academic {
        mild_puebi_connectors
            .iter()
            .chain(strong_ai_patterns.iter())
            .copied()
            .collect()
    } else {
        mild_puebi_connectors
            .iter()
            .chain(strong_ai_patterns.iter())
            .chain(fiction_ai_patterns.iter())
            .copied()
            .collect()
    };

    let human_slang_hits = human_slang_regex().find_iter(&lower_norm_text).count();

    let mut abstract_nom_count = 0usize;
    let mut formal_verb_count = 0usize;
    let mut alpha_word_count = 0usize;
    let mut alpha_char_sum = 0usize;

    for w in &all_words {
        if w.chars().any(|c| c.is_alphabetic()) {
            alpha_word_count += 1;
            alpha_char_sum += w.chars().count();
            if is_abstract_nominalization(w) {
                abstract_nom_count += 1;
            }
            if is_formal_circumfix_verb(w) {
                formal_verb_count += 1;
            }
        }
    }

    let avg_word_len = if alpha_word_count > 0 {
        alpha_char_sum as f64 / alpha_word_count as f64
    } else {
        0.0
    };
    let abstract_nom_ratio = if alpha_word_count > 0 {
        abstract_nom_count as f64 / alpha_word_count as f64
    } else {
        0.0
    };
    let formal_verb_ratio = if alpha_word_count > 0 {
        formal_verb_count as f64 / alpha_word_count as f64
    } else {
        0.0
    };

    let mut uniform_rhythm_flags = vec![false; raw_sentences.len()];
    let mut uniform_rhythm_count = 0usize;
    let mut long_unquoted_count = 0usize;
    let mut quoted_turn_count = 0usize;

    for (idx, norm_s) in norm_sentences.iter().enumerate() {
        let word_cnt = sentence_word_counts[idx];
        if norm_s.contains('"') {
            quoted_turn_count += 1;
        } else if word_cnt >= 25 {
            long_unquoted_count += 1;
        }

        if idx >= 2 && word_cnt >= 10 {
            let prev1 = sentence_word_counts[idx - 1] as isize;
            let prev2 = sentence_word_counts[idx - 2] as isize;
            let curr = word_cnt as isize;
            if (curr - prev1).abs() <= 2 && (prev1 - prev2).abs() <= 2 {
                uniform_rhythm_flags[idx] = true;
                uniform_rhythm_count += 1;
            }
        }
    }

    // =========================================================================
    // KALKULASI SKOR TERKALIBRASI
    // =========================================================================
    let mut ai_score = if total_words == 0 {
        0.0
    } else if total_words < 40 && watermark_count == 0 && homoglyph_count == 0 && ai_phrase_hits == 0 {
        42.0
    } else {
        49.0
    };

    if total_words > 0 {
        let word_conf = (total_words as f64 / 60.0).min(1.0);
        // 1. Burstiness Kontinu + Short-Text Damping (total_sentences < 5)
        let sent_damping = if total_sentences <= 1 {
            0.0
        } else if total_sentences < 5 {
            (total_sentences - 1) as f64 / 4.0
        } else {
            1.0
        };
        let burst_center = if is_academic { 0.35 } else { 0.50 };
        let burst_delta =
            ((burst_center - effective_burst) * 55.0).clamp(-18.0, 22.0) * sent_damping;
        ai_score += burst_delta;

        // 2. MATTR-50 terpusat pada rata-rata empiris bahasa Indonesia (~0.945)
        let mattr_conf = if total_words < 50 { 0.0 } else { 1.0 };
        let mattr_delta = ((0.945 - ttr) * 90.0).clamp(-5.0, 7.0) * mattr_conf;
        ai_score += mattr_delta;

        // 3. Densitas Frasa AI & Slang Manusia per 150 kata (floor 0.75)
        let norm_units = (total_words as f64 / 150.0).max(0.75);
        let mild_weight = if is_academic { 2.5 } else { 4.5 };
        let strong_weight = if is_academic { 7.5 } else { 7.0 };
        ai_score += ((mild_hits as f64 * mild_weight) + (strong_hits as f64 * strong_weight))
            / norm_units;

        if em_dash_count >= 2 {
            ai_score += ((em_dash_count as f64 / norm_units) * 3.0).min(8.0);
        }

        if !is_academic && human_slang_hits > 0 {
            ai_score -= ((human_slang_hits as f64 / norm_units) * 5.5).min(24.0);
        }

        // 4. Struktur Kalimat (ritme seragam & klausa panjang non-dialog)
        if total_sentences >= 4 && uniform_rhythm_count > 0 {
            let uni_ratio = uniform_rhythm_count as f64 / total_sentences as f64;
            ai_score += (uni_ratio * 18.0).min(9.0);
        }
        if long_unquoted_count > 0 && !is_academic {
            ai_score += (long_unquoted_count as f64 * 5.0).min(11.0);
        }

        // 5. Fitur Anti-Stealth AI & Human Empirical Anchors
        if is_academic {
            let (anchor_cats, anchor_hits) = count_academic_empirical_anchors(&norm_full_text);
            if anchor_cats > 0 {
                let credit =
                    (anchor_cats as f64 * 9.0 + (anchor_hits.min(6) as f64) * 1.5).min(30.0);
                ai_score -= credit;
            } else if total_words >= 80 {
                let norm_hits = normative_academic_regex().find_iter(&lower_norm_text).count();
                let mut stealth_acad_penalty: f64 = 6.0;
                if abstract_nom_ratio >= 0.055 {
                    stealth_acad_penalty += ((abstract_nom_ratio - 0.04) * 180.0).min(12.0);
                }
                if avg_word_len >= 6.4 {
                    stealth_acad_penalty += ((avg_word_len - 6.3) * 10.0).min(6.0);
                }
                if norm_hits >= 2 {
                    stealth_acad_penalty += (norm_hits as f64 * 2.5).min(8.0);
                }
                ai_score += stealth_acad_penalty.min(24.0);
            }
        } else {
            if avg_word_len > 5.95 {
                ai_score += ((avg_word_len - 5.95) * 18.0).min(11.0) * word_conf;
            } else if avg_word_len > 0.0 && avg_word_len < 5.65 {
                ai_score -= ((5.65 - avg_word_len) * 14.0).min(7.0) * word_conf;
            }

            let combined_formal_morph = abstract_nom_ratio * 1.4 + formal_verb_ratio;
            if combined_formal_morph > 0.075 {
                ai_score += ((combined_formal_morph - 0.075) * 150.0).min(15.0) * word_conf;
            } else if combined_formal_morph < 0.045 {
                ai_score -= 5.0 * word_conf;
            }

            if quoted_turn_count >= 3 {
                ai_score -= 9.0;
            }
        }

        // 6. Penalti Forensik Watermark & Homoglyph + Forensic Floor (>= 82.0)
        if watermark_count > 0 {
            ai_score += (watermark_count as f64 * 6.0).min(35.0);
        }
        if homoglyph_count > 0 {
            ai_score += (homoglyph_count as f64 * 6.0).min(35.0);
        }
        if watermark_count >= 2 || homoglyph_count >= 1 {
            ai_score = ai_score.max(82.0);
        }
    }

    let mut sentences = Vec::with_capacity(raw_sentences.len());
    for (idx, &s) in raw_sentences.iter().enumerate() {
        let s_for_wm = if idx == 0 {
            s.strip_prefix('\u{FEFF}').unwrap_or(s)
        } else {
            s
        };
        let norm_s_lower = norm_sentences[idx].to_lowercase();
        let word_cnt = sentence_word_counts[idx];

        let matched_pat = active_ai_patterns
            .iter()
            .find(|&&p| norm_s_lower.contains(p));
        let has_wm = has_invisible_char(s_for_wm);
        let homoglyph_found = find_sentence_homoglyphs(s);
        let uniform_rhythm = uniform_rhythm_flags[idx];

        let (status, reason) = if !homoglyph_found.is_empty() {
            (
                "homoglyph",
                format!(
                    "Manipulasi Homoglyph (Mixed-Script) terdeteksi: {}",
                    homoglyph_found.join(", ")
                ),
            )
        } else if has_wm {
            (
                "watermark",
                "Mengandung karakter Unicode tersembunyi (AI Watermark)".to_string(),
            )
        } else if let Some(pat) = matched_pat {
            (
                "ai",
                format!("Menggunakan frasa transisi/klise khas AI: \"{}\"", pat),
            )
        } else if uniform_rhythm {
            (
                "suspect",
                "Panjang & ritme kalimat terlalu seragam dengan 2 kalimat sebelumnya".to_string(),
            )
        } else if word_cnt >= 32 && !norm_sentences[idx].contains('"') && !is_academic {
            (
                "suspect",
                format!(
                    "Kalimat kompleks sangat panjang ({} kata) khas struktur LLM",
                    word_cnt
                ),
            )
        } else {
            ("human", "Ritme dan struktur kalimat natural".to_string())
        };

        sentences.push(SentenceAnnotation {
            text: s.to_string(),
            status: status.to_string(),
            reason,
        });
    }

    AuditResult {
        mode: mode.to_string(),
        sha256_hash,
        byte_size,
        audit_timestamp,
        total_words,
        total_sentences,
        avg_sentence_len,
        burstiness,
        ttr,
        ai_phrase_hits,
        human_slang_hits,
        watermark_count,
        watermarks,
        homoglyph_count,
        homoglyphs,
        metadata,
        ai_probability: ai_score.clamp(0.0, 99.0),
        sentences,
        extracted_text,
    }
}
