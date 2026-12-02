let currentMode = 'fiksi';
let currentLabel = 'Dokumen Tanpa Judul';
let currentDocxBase64 = null;
let lastAuditData = null;
let lastSentences = [];
let activeFilter = 'all';

const HOMOGLYPH_MAP = {
  '\u0430': 'a', '\u0410': 'A', '\u0435': 'e', '\u0415': 'E',
  '\u043E': 'o', '\u041E': 'O', '\u0440': 'p', '\u0420': 'P',
  '\u0441': 'c', '\u0421': 'C', '\u0443': 'y', '\u0445': 'x',
  '\u0425': 'X', '\u0456': 'i', '\u0406': 'I', '\u0458': 'j',
  '\u0455': 's', '\u0422': 'T', '\u041C': 'M', '\u041D': 'H',
  '\u041A': 'K', '\u0412': 'B', '\u03B1': 'a', '\u03BF': 'o',
  '\u03BD': 'v', '\u03C1': 'p', '\u0391': 'A', '\u0392': 'B',
  '\u0395': 'E', '\u0397': 'H', '\u0399': 'I', '\u039A': 'K',
  '\u039C': 'M', '\u039D': 'N', '\u039F': 'O', '\u03A1': 'P',
  '\u03A4': 'T', '\u03A7': 'X'
};

const HOMOGLYPH_REGEX = new RegExp(`[${Object.keys(HOMOGLYPH_MAP).join('')}]`, 'g');

const fileInput = document.getElementById('fileInput');
const uploadBtn = document.getElementById('uploadBtn');
const dragOverlay = document.getElementById('dragOverlay');
const textInput = document.getElementById('textInput');
const charCount = document.getElementById('charCount');
const fileNameEl = document.getElementById('fileName');
const statusIndicator = document.getElementById('statusIndicator');
const toastEl = document.getElementById('toast');
const normToggleBtn = document.getElementById('normToggleBtn');
const normPopover = document.getElementById('normPopover');
const downloadToggleBtn = document.getElementById('downloadToggleBtn');
const downloadPopover = document.getElementById('downloadPopover');
const exportReportBtn = document.getElementById('exportReportBtn');

let toastTimer;
function showToast(msg) {
  toastEl.textContent = msg;
  toastEl.classList.add('show');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toastEl.classList.remove('show'), 2600);
}

function setStatus(text, busy = false) {
  statusIndicator.querySelector('.status-text').textContent = text;
  statusIndicator.classList.toggle('busy', busy);
}

function updateCharCount() {
  charCount.textContent = `${textInput.value.length.toLocaleString('id-ID')} karakter`;
}

function getCleanBaseName(label) {
  if (!label || label === 'Dokumen Tanpa Judul' || label === 'Teks Manual') {
    return 'dokumen';
  }
  const stripped = label
    .replace(/\.(docx|txt)$/i, '')
    .replace(/_clean$/i, '')
    .replace(/[^a-zA-Z0-9_\-\s.]/g, '_')
    .trim()
    .replace(/\s+/g, '_');
  return stripped || 'dokumen';
}

function triggerBlobDownload(blob, filename) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  setTimeout(() => URL.revokeObjectURL(url), 10000);
}

function formatBytes(bytes) {
  if (bytes === null || bytes === undefined) return '—';
  if (bytes < 1024) return `${bytes.toLocaleString('id-ID')} B`;
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB (${bytes.toLocaleString('id-ID')} B)`;
  return `${(kb / 1024).toFixed(2)} MB (${bytes.toLocaleString('id-ID')} B)`;
}

// Mode Switcher
document.querySelectorAll('.mode-btn').forEach(btn => {
  btn.addEventListener('click', () => {
    document.querySelectorAll('.mode-btn').forEach(b => b.classList.remove('active'));
    btn.classList.add('active');
    currentMode = btn.dataset.mode;
    if (currentDocxBase64) {
      sendAudit(currentDocxBase64, true, currentLabel);
    } else if (textInput.value.trim()) {
      sendAudit(textInput.value, false, currentLabel);
    }
  });
});

// Sidebar Tabs
document.querySelectorAll('.tab-item').forEach(tab => {
  tab.addEventListener('click', () => {
    document.querySelectorAll('.tab-item').forEach(t => t.classList.remove('active'));
    document.querySelectorAll('.tab-content').forEach(p => p.classList.remove('active'));
    tab.classList.add('active');
    document.getElementById(`tab-${tab.dataset.tab}`).classList.add('active');
  });
});

// Inspector Filter Chips
document.querySelectorAll('.filter-chip').forEach(chip => {
  chip.addEventListener('click', () => {
    document.querySelectorAll('.filter-chip').forEach(c => c.classList.remove('active'));
    chip.classList.add('active');
    activeFilter = chip.dataset.filter;
    renderSentenceStream();
  });
});

function closeAllPopovers() {
  normPopover.classList.remove('visible');
  normToggleBtn.classList.remove('open');
  downloadPopover.classList.remove('visible');
  downloadToggleBtn.classList.remove('open');
}

// Normalizer Popover Toggle
normToggleBtn.addEventListener('click', (e) => {
  e.stopPropagation();
  const willOpen = !normPopover.classList.contains('visible');
  closeAllPopovers();
  if (willOpen) {
    normPopover.classList.add('visible');
    normToggleBtn.classList.add('open');
  }
});

// Download Popover Toggle
downloadToggleBtn.addEventListener('click', (e) => {
  e.stopPropagation();
  const willOpen = !downloadPopover.classList.contains('visible');
  closeAllPopovers();
  if (willOpen) {
    downloadPopover.classList.add('visible');
    downloadToggleBtn.classList.add('open');
  }
});

document.addEventListener('click', (e) => {
  if (
    !normPopover.contains(e.target) &&
    !normToggleBtn.contains(e.target) &&
    !downloadPopover.contains(e.target) &&
    !downloadToggleBtn.contains(e.target)
  ) {
    closeAllPopovers();
  }
});

// Apply Automatic Typography & Anti-Cheat Normalization
document.getElementById('applyNormBtn').addEventListener('click', async () => {
  let txt = textInput.value;
  if (!txt.trim()) {
    showToast('Tidak ada teks untuk dinormalisasi');
    return;
  }

  const changes = [];

  if (document.getElementById('optZeroWidth').checked) {
    let count = 0;
    txt = txt.replace(/[\u200B\u200C\u200D\u2060\uFEFF\u00AD]/g, () => { count++; return ''; });
    txt = txt.replace(/[\u202F\u00A0]/g, () => { count++; return ' '; });
    if (count > 0) changes.push(`${count} watermark`);
  }

  if (document.getElementById('optHomoglyph').checked) {
    let count = 0;
    txt = txt.replace(/[A-Za-z0-9\u0400-\u04FF\u0370-\u03FF]+/g, (tok) => {
      if (!/[A-Za-z]/.test(tok)) return tok;
      return tok.replace(HOMOGLYPH_REGEX, (ch) => { count++; return HOMOGLYPH_MAP[ch] || ch; });
    });
    if (count > 0) changes.push(`${count} homoglyph`);
  }

  if (document.getElementById('optTypography').checked) {
    let count = 0;
    txt = txt
      .replace(/[\u2014\u2013]/g, () => { count++; return '-'; })
      .replace(/[\u201C\u201D]/g, () => { count++; return '"'; })
      .replace(/[\u2018\u2019]/g, () => { count++; return "'"; })
      .replace(/\u2026/g, () => { count++; return '...'; });
    if (count > 0) changes.push(`${count} tipografi LLM`);
  }

  if (document.getElementById('optSpaces').checked) {
    let count = 0;
    txt = txt.replace(/ {2,}/g, () => { count++; return ' '; });
    txt = txt.replace(/[ \t]+$/gm, () => { count++; return ''; });
    if (count > 0) changes.push(`${count} spasi berlebih`);
  }

  closeAllPopovers();

  if (changes.length === 0) {
    showToast('Teks sudah bersih — tidak ada yang perlu dinormalisasi');
    return;
  }

  currentDocxBase64 = null;
  textInput.value = txt;
  updateCharCount();
  showToast(`Dibersihkan: ${changes.join(', ')}`);
  await sendAudit(txt, false, currentLabel);
});

// Download Clean .TXT
document.getElementById('dlTxtBtn').addEventListener('click', () => {
  const txt = textInput.value;
  if (!txt.trim()) {
    closeAllPopovers();
    showToast('Editor masih kosong — belum ada teks untuk diunduh');
    return;
  }
  const fname = `${getCleanBaseName(currentLabel)}_clean.txt`;
  const blob = new Blob([txt], { type: 'text/plain;charset=utf-8' });
  triggerBlobDownload(blob, fname);
  closeAllPopovers();
  showToast(`Diunduh: ${fname}`);
});

// Download Clean .DOCX via Backend OOXML ZipWriter
document.getElementById('dlDocxBtn').addEventListener('click', async () => {
  const txt = textInput.value;
  if (!txt.trim()) {
    closeAllPopovers();
    showToast('Editor masih kosong — belum ada teks untuk diunduh');
    return;
  }

  const fname = `${getCleanBaseName(currentLabel)}_clean.docx`;
  closeAllPopovers();
  setStatus('Mengekspor .docx', true);

  try {
    const res = await fetch('/api/export-docx', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ content: txt, filename: fname })
    });
    if (!res.ok) throw new Error('Export failed');
    const blob = await res.blob();
    triggerBlobDownload(blob, fname);
    setStatus('Siap', false);
    showToast(`Diunduh: ${fname}`);
  } catch (err) {
    setStatus('Error', true);
    showToast('Gagal mengekspor dokumen .docx');
  }
});

// Editor Events
textInput.addEventListener('input', () => {
  updateCharCount();
  currentDocxBase64 = null;
  if (currentLabel !== 'Teks Manual') {
    currentLabel = 'Teks Manual';
    fileNameEl.textContent = currentLabel;
  }
});

textInput.addEventListener('keydown', (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
    e.preventDefault();
    document.getElementById('auditBtn').click();
  }
});

// Full-Window Drag & Drop
let dragCounter = 0;
window.addEventListener('dragenter', (e) => {
  e.preventDefault();
  dragCounter++;
  dragOverlay.classList.add('visible');
});
window.addEventListener('dragover', (e) => e.preventDefault());
window.addEventListener('dragleave', (e) => {
  e.preventDefault();
  dragCounter--;
  if (dragCounter <= 0) {
    dragCounter = 0;
    dragOverlay.classList.remove('visible');
  }
});
window.addEventListener('drop', (e) => {
  e.preventDefault();
  dragCounter = 0;
  dragOverlay.classList.remove('visible');
  if (e.dataTransfer.files.length) handleFile(e.dataTransfer.files[0]);
});

uploadBtn.addEventListener('click', () => fileInput.click());
fileInput.addEventListener('change', () => {
  if (fileInput.files.length) handleFile(fileInput.files[0]);
  fileInput.value = '';
});

document.getElementById('clearBtn').addEventListener('click', () => {
  textInput.value = '';
  currentDocxBase64 = null;
  currentLabel = 'Dokumen Tanpa Judul';
  fileNameEl.textContent = currentLabel;
  updateCharCount();
  showToast('Editor dikosongkan');
});

document.getElementById('copyBtn').addEventListener('click', async () => {
  if (!textInput.value) return;
  await navigator.clipboard.writeText(textInput.value);
  showToast('Teks disalin ke clipboard');
});

document.getElementById('auditBtn').addEventListener('click', async () => {
  const text = textInput.value.trim();
  if (!text) {
    showToast('Masukkan teks atau buka file terlebih dahulu');
    return;
  }
  if (currentDocxBase64) {
    await sendAudit(currentDocxBase64, true, currentLabel);
  } else {
    await sendAudit(text, false, currentLabel);
  }
});

exportReportBtn.addEventListener('click', () => {
  if (!lastAuditData) {
    showToast('Jalankan audit terlebih dahulu sebelum mengekspor laporan');
    return;
  }
  exportForensicReport(lastAuditData, currentLabel);
});

async function handleFile(file) {
  currentLabel = file.name;
  fileNameEl.textContent = currentLabel;

  if (file.name.toLowerCase().endsWith('.docx')) {
    const buf = await file.arrayBuffer();
    const bytes = new Uint8Array(buf);
    let binary = '';
    for (let i = 0; i < bytes.byteLength; i++) binary += String.fromCharCode(bytes[i]);
    currentDocxBase64 = btoa(binary);
    await sendAudit(currentDocxBase64, true, currentLabel);
  } else {
    currentDocxBase64 = null;
    const text = await file.text();
    textInput.value = text;
    updateCharCount();
    await sendAudit(text, false, currentLabel);
  }
}

async function sendAudit(payload, isDocxBase64, label) {
  const btnLabel = document.querySelector('#auditBtn .btn-label');
  btnLabel.textContent = 'Memindai...';
  setStatus('Memindai', true);

  try {
    const res = await fetch('/api/audit', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        content: payload,
        is_docx_base64: isDocxBase64,
        mode: currentMode
      })
    });
    const data = await res.json();
    renderResult(data, label);
    setStatus('Siap', false);
  } catch (err) {
    setStatus('Error', true);
    showToast('Gagal terhubung ke engine Rust');
  } finally {
    btnLabel.textContent = 'Jalankan Audit';
  }
}

function escapeHtml(str) {
  return String(str).replace(/[&<>"']/g, m => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'
  }[m]));
}

function formatDate(iso) {
  if (!iso) return '—';
  const d = new Date(iso);
  if (isNaN(d.getTime())) return iso;
  return d.toLocaleString('id-ID', {
    day: '2-digit', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit', second: '2-digit'
  });
}

function formatDuration(mins) {
  if (mins === null || mins === undefined) return 'Tidak tercatat';
  if (mins < 60) return `${mins} menit`;
  const h = Math.floor(mins / 60);
  const m = mins % 60;
  return m > 0 ? `${h} jam ${m} menit` : `${h} jam`;
}

function getVerdictInfo(data) {
  if (data.homoglyph_count > 0) {
    return {
      pillClass: 'ai',
      barColor: 'var(--cheat)',
      reportClass: 'verdict-cheat',
      title: `Manipulasi Homoglyph (${data.homoglyph_count})`,
      caption: 'Terdeteksi karakter asing penyamar huruf Latin pada kata yang biasa digunakan untuk mengakali detektor.'
    };
  }
  if (data.ai_probability < 45) {
    return {
      pillClass: 'human',
      barColor: 'var(--ok)',
      reportClass: 'verdict-human',
      title: `Manusia (${data.ai_probability.toFixed(1)}% AI)`,
      caption: 'Variasi ritme kalimat, diksi, dan jangkar konteks sesuai pola tulisan manusia.'
    };
  }
  if (data.ai_probability < 50) {
    return {
      pillClass: 'suspect',
      barColor: 'var(--suspect)',
      reportClass: 'verdict-suspect',
      title: `Meragukan / Campuran (${data.ai_probability.toFixed(1)}% AI)`,
      caption: 'Terdapat campuran ciri struktural AI dan variasi manusia; tinjau sorotan per kalimat.'
    };
  }
  return {
    pillClass: 'ai',
    barColor: 'var(--warn)',
    reportClass: 'verdict-ai',
    title: `Terindikasi AI (${data.ai_probability.toFixed(1)}%)`,
    caption: 'Ditemukan kepadatan struktur LLM, ritme seragam, atau jejak watermark.'
  };
}

function renderResult(data, label) {
  lastAuditData = data;
  exportReportBtn.disabled = false;

  if (data.extracted_text !== null && data.extracted_text !== undefined) {
    textInput.value = data.extracted_text;
    updateCharCount();
  }
  fileNameEl.textContent = label;

  const humanPct = (100 - data.ai_probability).toFixed(1);
  document.getElementById('humanScore').textContent = `${humanPct}%`;
  document.getElementById('wordSent').textContent = `${data.total_words.toLocaleString('id-ID')} / ${data.total_sentences.toLocaleString('id-ID')}`;
  document.getElementById('burstinessVal').textContent = data.burstiness.toFixed(2);
  document.getElementById('ttrVal').textContent = data.ttr.toFixed(2);
  document.getElementById('markerVal').textContent = `${data.ai_phrase_hits} / ${data.human_slang_hits}`;

  const bar = document.getElementById('scoreBar');
  const badge = document.getElementById('verdictBadge');
  const caption = document.getElementById('verdictCaption');
  bar.style.width = `${humanPct}%`;

  const verdict = getVerdictInfo(data);
  bar.style.background = verdict.barColor;
  badge.className = `verdict-pill ${verdict.pillClass}`;
  badge.textContent = verdict.title;
  caption.textContent = verdict.caption;

  // Watermark Scanner
  const wmBadge = document.getElementById('wmTotalBadge');
  const wmList = document.getElementById('wmList');
  wmBadge.textContent = `${data.watermark_count} tersembunyi`;

  if (!data.watermarks.length) {
    wmList.innerHTML = '<div class="empty-note">Bersih — tidak ada karakter watermark atau tipografi mencurigakan.</div>';
  } else {
    wmList.innerHTML = data.watermarks.map(w => `
      <div class="wm-row">
        <div class="wm-info">
          <span class="wm-name">${escapeHtml(w.name)}</span>
          <span class="wm-code">${escapeHtml(w.code)}</span>
        </div>
        <div class="wm-meta">
          <span>${w.count}x</span>
          <span class="sev-pill sev-${w.severity}">${w.severity}</span>
        </div>
      </div>
    `).join('');
  }

  // Forensic Tab: SHA-256 Checksum
  const hashSizeBadge = document.getElementById('hashSizeBadge');
  const hashBox = document.getElementById('hashBox');
  hashSizeBadge.textContent = formatBytes(data.byte_size);
  hashBox.innerHTML = `
    <div class="hash-box-inner">
      <span class="hash-hex" id="sha256Text">${escapeHtml(data.sha256_hash || '—')}</span>
      <button type="button" class="btn-copy-hash" id="copyHashBtn" title="Salin SHA-256 Checksum">
        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <rect x="9" y="9" width="13" height="13" rx="2"/>
          <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>
        </svg>
        <span>Salin</span>
      </button>
    </div>
    <div class="meta-row"><span class="meta-key">Ukuran Sumber Audit</span><span class="meta-val">${escapeHtml(formatBytes(data.byte_size))}</span></div>
    <div class="meta-row"><span class="meta-key">Waktu Audit</span><span class="meta-val">${escapeHtml(formatDate(data.audit_timestamp))}</span></div>
  `;

  const copyHashBtn = document.getElementById('copyHashBtn');
  if (copyHashBtn && data.sha256_hash) {
    copyHashBtn.addEventListener('click', async () => {
      await navigator.clipboard.writeText(data.sha256_hash);
      showToast('SHA-256 checksum disalin ke clipboard');
    });
  }

  // Forensic Tab: Metadata .docx
  const metaBadge = document.getElementById('metaVerdictBadge');
  const metaBox = document.getElementById('metaBox');
  let forensicAlerts = data.homoglyph_count;

  if (!data.metadata) {
    metaBadge.className = 'meta-verdict-badge';
    metaBadge.textContent = 'TEKS BIASA';
    metaBox.innerHTML = '<div class="empty-note">Metadata hanya tersedia saat mengunggah file <strong>.docx</strong>.</div>';
  } else {
    const m = data.metadata;
    if (m.editing_verdict === 'ANOMALY' || m.editing_verdict === 'SUSPICIOUS') {
      forensicAlerts += 1;
    }
    const verdictLabels = {
      NORMAL: 'WAJAR',
      SUSPICIOUS: 'SINGKAT',
      ANOMALY: 'ANOMALI',
      UNKNOWN: 'TIDAK TERCATAT'
    };
    metaBadge.className = `meta-verdict-badge ${m.editing_verdict}`;
    metaBadge.textContent = verdictLabels[m.editing_verdict] || m.editing_verdict;

    metaBox.innerHTML = `
      <div class="meta-note-banner">${escapeHtml(m.editing_note)}</div>
      <div class="meta-row"><span class="meta-key">Total Waktu Edit</span><span class="meta-val">${escapeHtml(formatDuration(m.total_time_minutes))}</span></div>
      <div class="meta-row"><span class="meta-key">Jumlah Revisi</span><span class="meta-val">${escapeHtml(m.revision || '—')}</span></div>
      <div class="meta-row"><span class="meta-key">Author Asli</span><span class="meta-val">${escapeHtml(m.creator || '—')}</span></div>
      <div class="meta-row"><span class="meta-key">Terakhir Diubah Oleh</span><span class="meta-val">${escapeHtml(m.last_modified_by || '—')}</span></div>
      <div class="meta-row"><span class="meta-key">Tanggal Dibuat</span><span class="meta-val">${escapeHtml(formatDate(m.created_at))}</span></div>
      <div class="meta-row"><span class="meta-key">Terakhir Diubah</span><span class="meta-val">${escapeHtml(formatDate(m.modified_at))}</span></div>
      <div class="meta-row"><span class="meta-key">Aplikasi</span><span class="meta-val">${escapeHtml(m.application || '—')}</span></div>
    `;
  }

  // Forensic Tab: Homoglyph List
  const hgBadge = document.getElementById('homoglyphBadge');
  const hgList = document.getElementById('homoglyphList');
  hgBadge.textContent = `${data.homoglyph_count} karakter`;

  if (!data.homoglyphs.length) {
    hgList.innerHTML = '<div class="empty-note">Bersih — tidak ditemukan huruf Sirilik atau Yunani penyamar aksara Latin.</div>';
  } else {
    hgList.innerHTML = data.homoglyphs.map(h => `
      <div class="wm-row">
        <div class="wm-info">
          <span class="wm-name">${escapeHtml(h.script)} "${escapeHtml(h.char_str)}" → mirip Latin "${escapeHtml(h.looks_like)}"</span>
          <span class="wm-code">${escapeHtml(h.code)}</span>
        </div>
        <div class="wm-meta">
          <span>${h.count}x</span>
          <span class="sev-pill sev-CHEAT">CHEAT</span>
        </div>
      </div>
    `).join('');
  }

  const forensicChip = document.getElementById('forensicAlertChip');
  forensicChip.textContent = forensicAlerts;
  forensicChip.classList.toggle('alert', forensicAlerts > 0);

  // Sentence Inspector (hitung posisi karakter tiap kalimat di editor)
  const fullText = textInput.value;
  let searchCursor = 0;
  lastSentences = data.sentences.map(s => {
    const idx = fullText.indexOf(s.text, searchCursor);
    if (idx !== -1) {
      searchCursor = idx + s.text.length;
      return { ...s, start: idx, end: idx + s.text.length };
    }
    return { ...s, start: -1, end: -1 };
  });

  const flaggedCount = lastSentences.filter(s => s.status !== 'human').length;
  document.getElementById('flagCountChip').textContent = flaggedCount;
  renderSentenceStream();
}

function highlightInlineHomoglyphs(escapedText) {
  return escapedText.replace(HOMOGLYPH_REGEX, (ch) => {
    const latin = HOMOGLYPH_MAP[ch] || '?';
    return `<mark class="glyph-hit" title="Karakter asing (mirip '${latin}')">${ch}</mark>`;
  });
}

function jumpToEditorSentence(sentenceObj, cardEl) {
  const fullText = textInput.value;
  let start = sentenceObj.start;
  let end = sentenceObj.end;

  if (start < 0 || fullText.slice(start, end) !== sentenceObj.text) {
    start = fullText.indexOf(sentenceObj.text);
    if (start === -1) {
      showToast('Kalimat sudah berubah atau tidak ditemukan di editor');
      return;
    }
    end = start + sentenceObj.text.length;
  }

  const style = window.getComputedStyle(textInput);
  const mirror = document.createElement('div');
  const props = [
    'boxSizing', 'width', 'paddingTop', 'paddingRight', 'paddingBottom', 'paddingLeft',
    'borderTopWidth', 'borderRightWidth', 'borderBottomWidth', 'borderLeftWidth',
    'fontFamily', 'fontSize', 'fontWeight', 'lineHeight', 'letterSpacing', 'wordBreak'
  ];
  props.forEach(p => { mirror.style[p] = style[p]; });
  mirror.style.position = 'absolute';
  mirror.style.visibility = 'hidden';
  mirror.style.whiteSpace = 'pre-wrap';
  mirror.style.overflowWrap = 'break-word';
  mirror.textContent = fullText.slice(0, start);

  document.body.appendChild(mirror);
  const textHeightBefore = mirror.scrollHeight;
  document.body.removeChild(mirror);

  document.querySelectorAll('#highlightBox .sent.is-active').forEach(el => el.classList.remove('is-active'));
  if (cardEl) cardEl.classList.add('is-active');

  textInput.focus({ preventScroll: true });
  textInput.setSelectionRange(start, end);

  const targetScrollTop = Math.max(0, textHeightBefore - textInput.clientHeight * 0.32);
  textInput.scrollTo({ top: targetScrollTop, behavior: 'smooth' });
}

function renderSentenceStream() {
  const box = document.getElementById('highlightBox');
  const tooltip = document.getElementById('inspectorTooltip');

  if (!lastSentences.length) {
    box.innerHTML = '<div class="empty-note">Jalankan audit terlebih dahulu untuk melihat sorotan per kalimat.</div>';
    return;
  }

  const filtered = lastSentences
    .map((s, originalIdx) => ({ ...s, originalIdx }))
    .filter(s => {
      if (activeFilter === 'all') return true;
      if (activeFilter === 'flagged') return s.status !== 'human';
      return s.status === activeFilter;
    });

  if (!filtered.length) {
    box.innerHTML = '<div class="empty-note">Tidak ada kalimat yang cocok dengan filter ini.</div>';
    return;
  }

  const isCardMode = activeFilter !== 'all';
  box.innerHTML = filtered.map(s => {
    const cls = s.status !== 'human'
      ? `sent sent-${s.status}${isCardMode ? ' sent-card' : ''}`
      : 'sent';
    let htmlText = escapeHtml(s.text);
    if (s.status === 'homoglyph') {
      htmlText = highlightInlineHomoglyphs(htmlText);
    }
    return `<span class="${cls}" data-idx="${s.originalIdx}" data-reason="${escapeHtml(s.reason)}">${htmlText}</span> `;
  }).join('');

  box.querySelectorAll('.sent').forEach(el => {
    el.addEventListener('mouseenter', () => {
      tooltip.textContent = el.dataset.reason;
    });

    el.addEventListener('click', () => {
      const idx = Number(el.dataset.idx);
      const targetSentence = lastSentences[idx];
      if (targetSentence) {
        tooltip.textContent = targetSentence.reason;
        jumpToEditorSentence(targetSentence, el);
      }
    });
  });
}

function generateForensicReportHtml(data, label) {
  const verdict = getVerdictInfo(data);
  const humanPct = (100 - data.ai_probability).toFixed(1);
  const aiPct = data.ai_probability.toFixed(1);
  const modeLabel = data.mode === 'akademik' ? 'Akademik & Skripsi' : 'Fiksi & Novel';
  const charLen = textInput.value.length.toLocaleString('id-ID');
  const auditTimeStr = `${formatDate(data.audit_timestamp)} (${data.audit_timestamp || 'UTC'})`;

  const statusLabels = {
    homoglyph: 'HOMOGLYPH',
    watermark: 'WATERMARK',
    ai: 'FRASA AI',
    suspect: 'RITME / STRUKTUR'
  };

  let metadataSectionHtml = '';
  if (data.metadata) {
    const m = data.metadata;
    const verdictLabels = {
      NORMAL: 'WAJAR (NORMAL)',
      SUSPICIOUS: 'DURASI SINGKAT (SUSPICIOUS)',
      ANOMALY: 'ANOMALI KECEPATAN (ANOMALY)',
      UNKNOWN: 'TIDAK TERCATAT (UNKNOWN)'
    };
    metadataSectionHtml = `
      <section class="sec">
        <div class="sec-head">
          <h2>04. Audit Forensik Metadata Dokumen (.docx)</h2>
          <span class="tag tag-${escapeHtml(m.editing_verdict)}">${escapeHtml(verdictLabels[m.editing_verdict] || m.editing_verdict)}</span>
        </div>
        <div class="callout">${escapeHtml(m.editing_note)}</div>
        <table class="kv-table">
          <tbody>
            <tr><th>Author Asli (Creator)</th><td>${escapeHtml(m.creator || '—')}</td><th>Total Waktu Edit</th><td>${escapeHtml(formatDuration(m.total_time_minutes))}</td></tr>
            <tr><th>Terakhir Diubah Oleh</th><td>${escapeHtml(m.last_modified_by || '—')}</td><th>Jumlah Revisi</th><td>${escapeHtml(m.revision || '—')}</td></tr>
            <tr><th>Tanggal Dibuat</th><td>${escapeHtml(formatDate(m.created_at))}</td><th>Aplikasi Pembuat</th><td>${escapeHtml(m.application || '—')}</td></tr>
            <tr><th>Terakhir Diubah</th><td>${escapeHtml(formatDate(m.modified_at))}</td><th>Status Kewajaran</th><td>${escapeHtml(verdictLabels[m.editing_verdict] || m.editing_verdict)}</td></tr>
          </tbody>
        </table>
      </section>
    `;
  } else {
    metadataSectionHtml = `
      <section class="sec">
        <div class="sec-head">
          <h2>04. Audit Forensik Metadata Dokumen (.docx)</h2>
          <span class="tag">TEKS BIASA / NON-DOCX</span>
        </div>
        <p class="muted-box">Sumber audit merupakan teks murni (<code>.txt</code> atau input editor langsung) tanpa kontainer arsip OOXML <code>.docx</code>.</p>
      </section>
    `;
  }

  const wmRows = data.watermarks.length
    ? data.watermarks.map(w => `
        <tr>
          <td>${escapeHtml(w.name)}</td>
          <td class="mono">${escapeHtml(w.code)}</td>
          <td class="mono num">${w.count}x</td>
          <td><span class="tag tag-sev-${escapeHtml(w.severity)}">${escapeHtml(w.severity)}</span></td>
        </tr>
      `).join('')
    : '<tr><td colspan="4" class="empty-cell">Bersih — tidak ditemukan karakter watermark tersembunyi atau tipografi mencurigakan.</td></tr>';

  const hgRows = data.homoglyphs.length
    ? data.homoglyphs.map(h => `
        <tr>
          <td>Aksara ${escapeHtml(h.script)} "<strong>${escapeHtml(h.char_str)}</strong>"</td>
          <td class="mono">${escapeHtml(h.code)}</td>
          <td class="mono">Latin "${escapeHtml(h.looks_like)}"</td>
          <td class="mono num">${h.count}x</td>
        </tr>
      `).join('')
    : '<tr><td colspan="4" class="empty-cell">Bersih — tidak ditemukan substitusi homoglyph Sirilik/Yunani pada kata Latin.</td></tr>';

  const flaggedSentences = data.sentences
    .map((s, idx) => ({ ...s, no: idx + 1 }))
    .filter(s => s.status !== 'human');

  const flaggedRows = flaggedSentences.length
    ? flaggedSentences.map(s => {
        let safeText = escapeHtml(s.text);
        if (s.status === 'homoglyph') {
          safeText = safeText.replace(HOMOGLYPH_REGEX, (ch) => `<mark class="hg-mark">${ch}</mark>`);
        }
        return `
          <tr>
            <td class="mono num">#${s.no}</td>
            <td><span class="tag tag-st-${escapeHtml(s.status)}">${escapeHtml(statusLabels[s.status] || s.status.toUpperCase())}</span></td>
            <td>${escapeHtml(s.reason)}</td>
            <td class="sent-quote">${safeText}</td>
          </tr>
        `;
      }).join('')
    : '<tr><td colspan="4" class="empty-cell">Seluruh kalimat menunjukkan variasi ritme dan struktur diksi natural tanpa indikasi anomali spesifik.</td></tr>';

  return `<!DOCTYPE html>
<html lang="id">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Laporan Audit Forensik — ${escapeHtml(label)}</title>
  <style>
    :root {
      --ink: #141413;
      --ink-sec: #52514c;
      --ink-muted: #7c7b74;
      --line: #dfddd4;
      --line-strong: #141413;
      --bg-soft: #f6f5f0;
      --ok: #15803d;
      --ok-bg: #eef8f1;
      --warn: #b91c1c;
      --warn-bg: #fdf0ef;
      --suspect: #b45309;
      --suspect-bg: #fef7eb;
      --cheat: #be123c;
      --cheat-bg: #fff1f2;
      --wm: #6d28d9;
      --wm-bg: #f4f0fd;
      --sans: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
      --mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace;
    }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      font-family: var(--sans);
      color: var(--ink);
      background: #ecebe4;
      font-size: 13px;
      line-height: 1.55;
      -webkit-font-smoothing: antialiased;
      padding: 28px 16px 48px;
    }
    .toolbar {
      max-width: 880px;
      margin: 0 auto 16px;
      display: flex;
      justify-content: space-between;
      align-items: center;
      background: #141413;
      color: #ffffff;
      padding: 10px 18px;
      border-radius: 6px;
    }
    .toolbar-note { font-size: 12px; color: #d4d3cb; }
    .btn-print {
      background: #ffffff;
      color: #141413;
      border: none;
      font-family: var(--sans);
      font-size: 12.5px;
      font-weight: 700;
      padding: 7px 14px;
      border-radius: 4px;
      cursor: pointer;
    }
    .btn-print:hover { background: #e8e7df; }
    .sheet {
      max-width: 880px;
      margin: 0 auto;
      background: #ffffff;
      border: 1px solid #d4d2c8;
      padding: 40px 44px;
      box-shadow: 0 10px 30px rgba(0, 0, 0, 0.06);
    }
    .report-header {
      border-bottom: 2.5px solid var(--line-strong);
      padding-bottom: 18px;
      margin-bottom: 24px;
      display: flex;
      justify-content: space-between;
      align-items: flex-end;
      gap: 20px;
    }
    .kicker {
      font-family: var(--mono);
      font-size: 10.5px;
      font-weight: 700;
      letter-spacing: 0.1em;
      text-transform: uppercase;
      color: var(--ink-sec);
      margin-bottom: 5px;
    }
    .report-title {
      font-size: 19px;
      font-weight: 800;
      letter-spacing: -0.02em;
      line-height: 1.2;
    }
    .report-meta {
      text-align: right;
      font-family: var(--mono);
      font-size: 11px;
      color: var(--ink-sec);
      flex-shrink: 0;
    }
    .sec { margin-bottom: 26px; }
    .sec:last-child { margin-bottom: 0; }
    .sec-head {
      display: flex;
      justify-content: space-between;
      align-items: center;
      border-bottom: 1px solid var(--ink);
      padding-bottom: 6px;
      margin-bottom: 12px;
    }
    .sec-head h2 {
      font-size: 12px;
      font-weight: 700;
      text-transform: uppercase;
      letter-spacing: 0.06em;
    }
    .kv-table, .data-table {
      width: 100%;
      border-collapse: collapse;
      font-size: 12.5px;
    }
    .kv-table th, .kv-table td, .data-table th, .data-table td {
      border: 1px solid var(--line);
      padding: 8px 10px;
      text-align: left;
      vertical-align: top;
    }
    .kv-table th {
      width: 20%;
      background: var(--bg-soft);
      font-weight: 600;
      color: var(--ink-sec);
    }
    .kv-table td { width: 30%; }
    .data-table th {
      background: var(--bg-soft);
      font-size: 11px;
      font-weight: 700;
      text-transform: uppercase;
      letter-spacing: 0.04em;
      color: var(--ink-sec);
    }
    .hash-cell {
      font-family: var(--mono);
      font-size: 11.5px;
      font-weight: 600;
      word-break: break-all;
      background: #faf9f5;
    }
    .verdict-grid {
      display: grid;
      grid-template-columns: 1.25fr 1fr;
      gap: 14px;
      margin-bottom: 12px;
    }
    .verdict-box {
      border: 1.5px solid var(--ink);
      padding: 16px 18px;
      border-radius: 4px;
    }
    .verdict-human { border-color: var(--ok); background: var(--ok-bg); }
    .verdict-suspect { border-color: var(--suspect); background: var(--suspect-bg); }
    .verdict-ai { border-color: var(--warn); background: var(--warn-bg); }
    .verdict-cheat { border-color: var(--cheat); background: var(--cheat-bg); }
    .verdict-label {
      font-size: 16px;
      font-weight: 800;
      margin-bottom: 4px;
    }
    .verdict-desc { font-size: 12px; color: var(--ink-sec); }
    .prob-box {
      border: 1px solid var(--line);
      background: var(--bg-soft);
      padding: 14px 16px;
      border-radius: 4px;
      display: flex;
      flex-direction: column;
      justify-content: center;
    }
    .prob-nums {
      display: flex;
      justify-content: space-between;
      font-family: var(--mono);
      font-size: 14px;
      font-weight: 700;
      margin-bottom: 8px;
    }
    .dual-bar {
      height: 8px;
      background: #f2d6d4;
      border-radius: 3px;
      overflow: hidden;
    }
    .dual-fill {
      height: 100%;
      background: var(--ok);
    }
    .metrics-grid {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 10px;
    }
    .metric-card {
      border: 1px solid var(--line);
      padding: 10px 12px;
    }
    .metric-name { font-size: 11px; color: var(--ink-muted); text-transform: uppercase; letter-spacing: 0.04em; }
    .metric-val { font-family: var(--mono); font-size: 15px; font-weight: 700; margin-top: 2px; }
    .callout, .muted-box {
      border: 1px solid var(--line);
      border-left: 3px solid var(--ink);
      background: var(--bg-soft);
      padding: 9px 12px;
      margin-bottom: 10px;
      font-size: 12px;
    }
    .sub-grid {
      display: grid;
      grid-template-columns: 1fr 1fr;
      gap: 14px;
    }
    .sub-title {
      font-size: 11.5px;
      font-weight: 700;
      margin-bottom: 6px;
      color: var(--ink-sec);
    }
    .mono { font-family: var(--mono); font-size: 11.5px; }
    .num { text-align: right; white-space: nowrap; }
    .tag {
      display: inline-block;
      font-family: var(--mono);
      font-size: 10px;
      font-weight: 700;
      padding: 2px 6px;
      border-radius: 3px;
      background: var(--bg-soft);
      border: 1px solid var(--line);
    }
    .tag-NORMAL { background: var(--ok-bg); color: var(--ok); border-color: #b7e4c7; }
    .tag-SUSPICIOUS, .tag-st-suspect { background: var(--suspect-bg); color: var(--suspect); border-color: #f6d592; }
    .tag-ANOMALY, .tag-sev-CHEAT, .tag-st-homoglyph { background: var(--cheat-bg); color: var(--cheat); border-color: #fecdd3; }
    .tag-sev-HIGH, .tag-st-watermark { background: var(--wm-bg); color: var(--wm); border-color: #ddd6fe; }
    .tag-sev-MEDIUM, .tag-st-ai { background: var(--warn-bg); color: var(--warn); border-color: #fecaca; }
    .sent-quote { font-size: 12px; line-height: 1.5; }
    .hg-mark { background: var(--cheat); color: #fff; font-weight: 700; padding: 0 2px; border-radius: 2px; }
    .empty-cell { color: var(--ink-muted); font-style: italic; text-align: center; padding: 12px; }
    .report-footer {
      margin-top: 28px;
      padding-top: 12px;
      border-top: 1px solid var(--line);
      display: flex;
      justify-content: space-between;
      font-family: var(--mono);
      font-size: 10.5px;
      color: var(--ink-muted);
    }
    @media print {
      @page { size: A4; margin: 14mm 15mm; }
      body {
        background: #ffffff;
        padding: 0;
        -webkit-print-color-adjust: exact;
        print-color-adjust: exact;
      }
      .no-print { display: none !important; }
      .sheet {
        max-width: 100%;
        border: none;
        box-shadow: none;
        padding: 0;
      }
      tr, .verdict-box, .metric-card { break-inside: avoid; }
    }
  </style>
</head>
<body>
  <div class="toolbar no-print">
    <span class="toolbar-note">Lembar Bukti Audit Forensik Mandiri (Offline-Ready HTML)</span>
    <button type="button" class="btn-print" onclick="window.print()">Cetak / Simpan PDF</button>
  </div>

  <main class="sheet">
    <header class="report-header">
      <div>
        <div class="kicker">Official Verification Certificate</div>
        <h1 class="report-title">CEK-AI — FORENSIC LINGUISTIC &amp; DOCUMENT AUDIT REPORT</h1>
      </div>
      <div class="report-meta">
        <div>WAKTU AUDIT</div>
        <div><strong>${escapeHtml(auditTimeStr)}</strong></div>
      </div>
    </header>

    <section class="sec">
      <div class="sec-head">
        <h2>01. Identitas Dokumen &amp; Sidik Jari Kriptografi</h2>
        <span class="tag">FIPS 180-4 SHA-256</span>
      </div>
      <table class="kv-table">
        <tbody>
          <tr>
            <th>Nama File / Dokumen</th>
            <td><strong>${escapeHtml(label)}</strong></td>
            <th>Mode Analisis</th>
            <td>${escapeHtml(modeLabel)}</td>
          </tr>
          <tr>
            <th>Ukuran Raw Bytes</th>
            <td class="mono">${escapeHtml(formatBytes(data.byte_size))}</td>
            <th>Panjang Karakter</th>
            <td class="mono">${charLen} karakter</td>
          </tr>
          <tr>
            <th>SHA-256 File Hash</th>
            <td colspan="3" class="hash-cell">${escapeHtml(data.sha256_hash || '—')}</td>
          </tr>
        </tbody>
      </table>
    </section>

    <section class="sec">
      <div class="sec-head">
        <h2>02. Ringkasan Vonis &amp; Metrik Statistik Linguistik</h2>
        <span class="tag">TERKALIBRASI MATTR-50</span>
      </div>
      <div class="verdict-grid">
        <div class="verdict-box ${verdict.reportClass}">
          <div class="verdict-label">${escapeHtml(verdict.title)}</div>
          <div class="verdict-desc">${escapeHtml(verdict.caption)}</div>
        </div>
        <div class="prob-box">
          <div class="prob-nums">
            <span>HUMAN: ${humanPct}%</span>
            <span>AI: ${aiPct}%</span>
          </div>
          <div class="dual-bar">
            <div class="dual-fill" style="width: ${humanPct}%"></div>
          </div>
        </div>
      </div>

      <div class="metrics-grid">
        <div class="metric-card">
          <div class="metric-name">Total Kata</div>
          <div class="metric-val">${data.total_words.toLocaleString('id-ID')}</div>
        </div>
        <div class="metric-card">
          <div class="metric-name">Total Kalimat</div>
          <div class="metric-val">${data.total_sentences.toLocaleString('id-ID')} (${data.avg_sentence_len.toFixed(1)} kata/kal)</div>
        </div>
        <div class="metric-card">
          <div class="metric-name">Burstiness (Variasi Ritme)</div>
          <div class="metric-val">${data.burstiness.toFixed(2)}</div>
        </div>
        <div class="metric-card">
          <div class="metric-name">Variasi Kosakata (MATTR-50)</div>
          <div class="metric-val">${data.ttr.toFixed(2)}</div>
        </div>
        <div class="metric-card">
          <div class="metric-name">Frasa AI vs Penanda Natural</div>
          <div class="metric-val">${data.ai_phrase_hits} AI / ${data.human_slang_hits} ID</div>
        </div>
        <div class="metric-card">
          <div class="metric-name">Jejak Forensik Karakter</div>
          <div class="metric-val">${data.watermark_count} WM / ${data.homoglyph_count} HG</div>
        </div>
      </div>
    </section>

    ${metadataSectionHtml.replace('04. Audit', '03. Audit')}

    <section class="sec">
      <div class="sec-head">
        <h2>04. Temuan Watermark Unicode &amp; Manipulasi Homoglyph</h2>
        <span class="tag">${data.watermark_count + data.homoglyph_count} TEMUAN KRITIS</span>
      </div>
      <div class="sub-grid">
        <div>
          <div class="sub-title">A. Pemindaian Karakter Tersembunyi &amp; Tipografi</div>
          <table class="data-table">
            <thead>
              <tr><th>Karakter</th><th>Kode</th><th>Jml</th><th>Level</th></tr>
            </thead>
            <tbody>${wmRows}</tbody>
          </table>
        </div>
        <div>
          <div class="sub-title">B. Substitusi Homoglyph (Mixed-Script)</div>
          <table class="data-table">
            <thead>
              <tr><th>Aksara Asing</th><th>Kode</th><th>Target</th><th>Jml</th></tr>
            </thead>
            <tbody>${hgRows}</tbody>
          </table>
        </div>
      </div>
    </section>

    <section class="sec">
      <div class="sec-head">
        <h2>05. Daftar Kalimat Terdeteksi (${flaggedSentences.length} dari ${data.sentences.length} Kalimat)</h2>
        <span class="tag">SENTENCE INSPECTOR</span>
      </div>
      <table class="data-table">
        <thead>
          <tr>
            <th style="width:52px">No.</th>
            <th style="width:120px">Status</th>
            <th style="width:230px">Alasan Deteksi</th>
            <th>Kutipan Kalimat</th>
          </tr>
        </thead>
        <tbody>${flaggedRows}</tbody>
      </table>
    </section>

    <footer class="report-footer">
      <span>Dihasilkan secara lokal oleh CEK-AI Forensic Auditor (Rust Engine v0.1)</span>
      <span>SHA-256 Prefix: ${escapeHtml((data.sha256_hash || '').slice(0, 16))}…</span>
    </footer>
  </main>
</body>
</html>`;
}

function exportForensicReport(data, label) {
  const html = generateForensicReportHtml(data, label);
  const blob = new Blob([html], { type: 'text/html;charset=utf-8' });
  const reportFilename = `${getCleanBaseName(label)}_audit_report.html`;

  const previewUrl = URL.createObjectURL(blob);
  const win = window.open(previewUrl, '_blank');
  triggerBlobDownload(blob, reportFilename);

  if (win) {
    setTimeout(() => URL.revokeObjectURL(previewUrl), 60000);
    showToast(`Laporan dibuka & diunduh: ${reportFilename}`);
  } else {
    URL.revokeObjectURL(previewUrl);
    showToast(`Laporan diunduh: ${reportFilename}`);
  }
}


function generateForensicReportHtml(data, label) {
  const verdict = getVerdictInfo(data);
  const humanPct = (100 - data.ai_probability).toFixed(1);
  const aiPct = data.ai_probability.toFixed(1);
  const modeLabel = data.mode === 'akademik' ? 'Akademik & Skripsi' : 'Fiksi & Novel';
  const charLen = textInput.value.length.toLocaleString('id-ID');
  const auditTimeStr = `${formatDate(data.audit_timestamp)} (${data.audit_timestamp || 'UTC'})`;

  const statusLabels = {
    homoglyph: 'HOMOGLYPH',
    watermark: 'WATERMARK',
    ai: 'FRASA AI',
    suspect: 'RITME / STRUKTUR'
  };

  let metadataSectionHtml = '';
  if (data.metadata) {
    const m = data.metadata;
    const verdictLabels = {
      NORMAL: 'WAJAR (NORMAL)',
      SUSPICIOUS: 'DURASI SINGKAT (SUSPICIOUS)',
      ANOMALY: 'ANOMALI KECEPATAN (ANOMALY)',
      UNKNOWN: 'TIDAK TERCATAT (UNKNOWN)'
    };
    metadataSectionHtml = `
      <section class="sec">
        <div class="sec-head">
          <h2>04. Audit Forensik Metadata Dokumen (.docx)</h2>
          <span class="tag tag-${escapeHtml(m.editing_verdict)}">${escapeHtml(verdictLabels[m.editing_verdict] || m.editing_verdict)}</span>
        </div>
        <div class="callout">${escapeHtml(m.editing_note)}</div>
        <table class="kv-table">
          <tbody>
            <tr><th>Author Asli (Creator)</th><td>${escapeHtml(m.creator || '—')}</td><th>Total Waktu Edit</th><td>${escapeHtml(formatDuration(m.total_time_minutes))}</td></tr>
            <tr><th>Terakhir Diubah Oleh</th><td>${escapeHtml(m.last_modified_by || '—')}</td><th>Jumlah Revisi</th><td>${escapeHtml(m.revision || '—')}</td></tr>
            <tr><th>Tanggal Dibuat</th><td>${escapeHtml(formatDate(m.created_at))}</td><th>Aplikasi Pembuat</th><td>${escapeHtml(m.application || '—')}</td></tr>
            <tr><th>Terakhir Diubah</th><td>${escapeHtml(formatDate(m.modified_at))}</td><th>Status Kewajaran</th><td>${escapeHtml(verdictLabels[m.editing_verdict] || m.editing_verdict)}</td></tr>
          </tbody>
        </table>
      </section>
    `;
  } else {
    metadataSectionHtml = `
      <section class="sec">
        <div class="sec-head">
          <h2>04. Audit Forensik Metadata Dokumen (.docx)</h2>
          <span class="tag">TEKS BIASA / NON-DOCX</span>
        </div>
        <p class="muted-box">Sumber audit merupakan teks murni (<code>.txt</code> atau input editor langsung) tanpa kontainer arsip OOXML <code>.docx</code>.</p>
      </section>
    `;
  }

  const wmRows = data.watermarks.length
    ? data.watermarks.map(w => `
        <tr>
          <td>${escapeHtml(w.name)}</td>
          <td class="mono">${escapeHtml(w.code)}</td>
          <td class="mono num">${w.count}x</td>
          <td><span class="tag tag-sev-${escapeHtml(w.severity)}">${escapeHtml(w.severity)}</span></td>
        </tr>
      `).join('')
    : '<tr><td colspan="4" class="empty-cell">Bersih — tidak ditemukan karakter watermark tersembunyi atau tipografi mencurigakan.</td></tr>';

  const hgRows = data.homoglyphs.length
    ? data.homoglyphs.map(h => `
        <tr>
          <td>Aksara ${escapeHtml(h.script)} "<strong>${escapeHtml(h.char_str)}</strong>"</td>
          <td class="mono">${escapeHtml(h.code)}</td>
          <td class="mono">Latin "${escapeHtml(h.looks_like)}"</td>
          <td class="mono num">${h.count}x</td>
        </tr>
      `).join('')
    : '<tr><td colspan="4" class="empty-cell">Bersih — tidak ditemukan substitusi homoglyph Sirilik/Yunani pada kata Latin.</td></tr>';

  const flaggedSentences = data.sentences
    .map((s, idx) => ({ ...s, no: idx + 1 }))
    .filter(s => s.status !== 'human');

  const flaggedRows = flaggedSentences.length
    ? flaggedSentences.map(s => {
        let safeText = escapeHtml(s.text);
        if (s.status === 'homoglyph') {
          safeText = safeText.replace(HOMOGLYPH_REGEX, (ch) => `<mark class="hg-mark">${ch}</mark>`);
        }
        return `
          <tr>
            <td class="mono num">#${s.no}</td>
            <td><span class="tag tag-st-${escapeHtml(s.status)}">${escapeHtml(statusLabels[s.status] || s.status.toUpperCase())}</span></td>
            <td>${escapeHtml(s.reason)}</td>
            <td class="sent-quote">${safeText}</td>
          </tr>
        `;
      }).join('')
    : '<tr><td colspan="4" class="empty-cell">Seluruh kalimat menunjukkan variasi ritme dan struktur diksi natural tanpa indikasi anomali spesifik.</td></tr>';

  return `<!DOCTYPE html>
<html lang="id">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Laporan Audit Forensik — ${escapeHtml(label)}</title>
  <style>
    :root {
      --ink: #141413;
      --ink-sec: #52514c;
      --ink-muted: #7c7b74;
      --line: #dfddd4;
      --line-strong: #141413;
      --bg-soft: #f6f5f0;
      --ok: #15803d;
      --ok-bg: #eef8f1;
      --warn: #b91c1c;
      --warn-bg: #fdf0ef;
      --suspect: #b45309;
      --suspect-bg: #fef7eb;
      --cheat: #be123c;
      --cheat-bg: #fff1f2;
      --wm: #6d28d9;
      --wm-bg: #f4f0fd;
      --sans: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
      --mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace;
    }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      font-family: var(--sans);
      color: var(--ink);
      background: #ecebe4;
      font-size: 13px;
      line-height: 1.55;
      -webkit-font-smoothing: antialiased;
      padding: 28px 16px 48px;
    }
    .toolbar {
      max-width: 880px;
      margin: 0 auto 16px;
      display: flex;
      justify-content: space-between;
      align-items: center;
      background: #141413;
      color: #ffffff;
      padding: 10px 18px;
      border-radius: 6px;
    }
    .toolbar-note { font-size: 12px; color: #d4d3cb; }
    .btn-print {
      background: #ffffff;
      color: #141413;
      border: none;
      font-family: var(--sans);
      font-size: 12.5px;
      font-weight: 700;
      padding: 7px 14px;
      border-radius: 4px;
      cursor: pointer;
    }
    .btn-print:hover { background: #e8e7df; }
    .sheet {
      max-width: 880px;
      margin: 0 auto;
      background: #ffffff;
      border: 1px solid #d4d2c8;
      padding: 40px 44px;
      box-shadow: 0 10px 30px rgba(0, 0, 0, 0.06);
    }
    .report-header {
      border-bottom: 2.5px solid var(--line-strong);
      padding-bottom: 18px;
      margin-bottom: 24px;
      display: flex;
      justify-content: space-between;
      align-items: flex-end;
      gap: 20px;
    }
    .kicker {
      font-family: var(--mono);
      font-size: 10.5px;
      font-weight: 700;
      letter-spacing: 0.1em;
      text-transform: uppercase;
      color: var(--ink-sec);
      margin-bottom: 5px;
    }
    .report-title {
      font-size: 19px;
      font-weight: 800;
      letter-spacing: -0.02em;
      line-height: 1.2;
    }
    .report-meta {
      text-align: right;
      font-family: var(--mono);
      font-size: 11px;
      color: var(--ink-sec);
      flex-shrink: 0;
    }
    .sec { margin-bottom: 26px; }
    .sec:last-child { margin-bottom: 0; }
    .sec-head {
      display: flex;
      justify-content: space-between;
      align-items: center;
      border-bottom: 1px solid var(--ink);
      padding-bottom: 6px;
      margin-bottom: 12px;
    }
    .sec-head h2 {
      font-size: 12px;
      font-weight: 700;
      text-transform: uppercase;
      letter-spacing: 0.06em;
    }
    .kv-table, .data-table {
      width: 100%;
      border-collapse: collapse;
      font-size: 12.5px;
    }
    .kv-table th, .kv-table td, .data-table th, .data-table td {
      border: 1px solid var(--line);
      padding: 8px 10px;
      text-align: left;
      vertical-align: top;
    }
    .kv-table th {
      width: 20%;
      background: var(--bg-soft);
      font-weight: 600;
      color: var(--ink-sec);
    }
    .kv-table td { width: 30%; }
    .data-table th {
      background: var(--bg-soft);
      font-size: 11px;
      font-weight: 700;
      text-transform: uppercase;
      letter-spacing: 0.04em;
      color: var(--ink-sec);
    }
    .hash-cell {
      font-family: var(--mono);
      font-size: 11.5px;
      font-weight: 600;
      word-break: break-all;
      background: #faf9f5;
    }
    .verdict-grid {
      display: grid;
      grid-template-columns: 1.25fr 1fr;
      gap: 14px;
      margin-bottom: 12px;
    }
    .verdict-box {
      border: 1.5px solid var(--ink);
      padding: 16px 18px;
      border-radius: 4px;
    }
    .verdict-human { border-color: var(--ok); background: var(--ok-bg); }
    .verdict-suspect { border-color: var(--suspect); background: var(--suspect-bg); }
    .verdict-ai { border-color: var(--warn); background: var(--warn-bg); }
    .verdict-cheat { border-color: var(--cheat); background: var(--cheat-bg); }
    .verdict-label {
      font-size: 16px;
      font-weight: 800;
      margin-bottom: 4px;
    }
    .verdict-desc { font-size: 12px; color: var(--ink-sec); }
    .prob-box {
      border: 1px solid var(--line);
      background: var(--bg-soft);
      padding: 14px 16px;
      border-radius: 4px;
      display: flex;
      flex-direction: column;
      justify-content: center;
    }
    .prob-nums {
      display: flex;
      justify-content: space-between;
      font-family: var(--mono);
      font-size: 14px;
      font-weight: 700;
      margin-bottom: 8px;
    }
    .dual-bar {
      height: 8px;
      background: #f2d6d4;
      border-radius: 3px;
      overflow: hidden;
    }
    .dual-fill {
      height: 100%;
      background: var(--ok);
    }
    .metrics-grid {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 10px;
    }
    .metric-card {
      border: 1px solid var(--line);
      padding: 10px 12px;
    }
    .metric-name { font-size: 11px; color: var(--ink-muted); text-transform: uppercase; letter-spacing: 0.04em; }
    .metric-val { font-family: var(--mono); font-size: 15px; font-weight: 700; margin-top: 2px; }
    .callout, .muted-box {
      border: 1px solid var(--line);
      border-left: 3px solid var(--ink);
      background: var(--bg-soft);
      padding: 9px 12px;
      margin-bottom: 10px;
      font-size: 12px;
    }
    .sub-grid {
      display: grid;
      grid-template-columns: 1fr 1fr;
      gap: 14px;
    }
    .sub-title {
      font-size: 11.5px;
      font-weight: 700;
      margin-bottom: 6px;
      color: var(--ink-sec);
    }
    .mono { font-family: var(--mono); font-size: 11.5px; }
    .num { text-align: right; white-space: nowrap; }
    .tag {
      display: inline-block;
      font-family: var(--mono);
      font-size: 10px;
      font-weight: 700;
      padding: 2px 6px;
      border-radius: 3px;
      background: var(--bg-soft);
      border: 1px solid var(--line);
    }
    .tag-NORMAL { background: var(--ok-bg); color: var(--ok); border-color: #b7e4c7; }
    .tag-SUSPICIOUS, .tag-st-suspect { background: var(--suspect-bg); color: var(--suspect); border-color: #f6d592; }
    .tag-ANOMALY, .tag-sev-CHEAT, .tag-st-homoglyph { background: var(--cheat-bg); color: var(--cheat); border-color: #fecdd3; }
    .tag-sev-HIGH, .tag-st-watermark { background: var(--wm-bg); color: var(--wm); border-color: #ddd6fe; }
    .tag-sev-MEDIUM, .tag-st-ai { background: var(--warn-bg); color: var(--warn); border-color: #fecaca; }
    .sent-quote { font-size: 12px; line-height: 1.5; }
    .hg-mark { background: var(--cheat); color: #fff; font-weight: 700; padding: 0 2px; border-radius: 2px; }
    .empty-cell { color: var(--ink-muted); font-style: italic; text-align: center; padding: 12px; }
    .report-footer {
      margin-top: 28px;
      padding-top: 12px;
      border-top: 1px solid var(--line);
      display: flex;
      justify-content: space-between;
      font-family: var(--mono);
      font-size: 10.5px;
      color: var(--ink-muted);
    }
    @media print {
      @page { size: A4; margin: 14mm 15mm; }
      body {
        background: #ffffff;
        padding: 0;
        -webkit-print-color-adjust: exact;
        print-color-adjust: exact;
      }
      .no-print { display: none !important; }
      .sheet {
        max-width: 100%;
        border: none;
        box-shadow: none;
        padding: 0;
      }
      tr, .verdict-box, .metric-card { break-inside: avoid; }
    }
  </style>
</head>
<body>
  <div class="toolbar no-print">
    <span class="toolbar-note">Lembar Bukti Audit Forensik Mandiri (Offline-Ready HTML)</span>
    <button type="button" class="btn-print" onclick="window.print()">Cetak / Simpan PDF</button>
  </div>

  <main class="sheet">
    <header class="report-header">
      <div>
        <div class="kicker">Official Verification Certificate</div>
        <h1 class="report-title">CEK-AI — FORENSIC LINGUISTIC &amp; DOCUMENT AUDIT REPORT</h1>
      </div>
      <div class="report-meta">
        <div>WAKTU AUDIT</div>
        <div><strong>${escapeHtml(auditTimeStr)}</strong></div>
      </div>
    </header>

    <section class="sec">
      <div class="sec-head">
        <h2>01. Identitas Dokumen &amp; Sidik Jari Kriptografi</h2>
        <span class="tag">FIPS 180-4 SHA-256</span>
      </div>
      <table class="kv-table">
        <tbody>
          <tr>
            <th>Nama File / Dokumen</th>
            <td><strong>${escapeHtml(label)}</strong></td>
            <th>Mode Analisis</th>
            <td>${escapeHtml(modeLabel)}</td>
          </tr>
          <tr>
            <th>Ukuran Raw Bytes</th>
            <td class="mono">${escapeHtml(formatBytes(data.byte_size))}</td>
            <th>Panjang Karakter</th>
            <td class="mono">${charLen} karakter</td>
          </tr>
          <tr>
            <th>SHA-256 File Hash</th>
            <td colspan="3" class="hash-cell">${escapeHtml(data.sha256_hash || '—')}</td>
          </tr>
        </tbody>
      </table>
    </section>

    <section class="sec">
      <div class="sec-head">
        <h2>02. Ringkasan Vonis &amp; Metrik Statistik Linguistik</h2>
        <span class="tag">TERKALIBRASI MATTR-50</span>
      </div>
      <div class="verdict-grid">
        <div class="verdict-box ${verdict.reportClass}">
          <div class="verdict-label">${escapeHtml(verdict.title)}</div>
          <div class="verdict-desc">${escapeHtml(verdict.caption)}</div>
        </div>
        <div class="prob-box">
          <div class="prob-nums">
            <span>HUMAN: ${humanPct}%</span>
            <span>AI: ${aiPct}%</span>
          </div>
          <div class="dual-bar">
            <div class="dual-fill" style="width: ${humanPct}%"></div>
          </div>
        </div>
      </div>

      <div class="metrics-grid">
        <div class="metric-card">
          <div class="metric-name">Total Kata</div>
          <div class="metric-val">${data.total_words.toLocaleString('id-ID')}</div>
        </div>
        <div class="metric-card">
          <div class="metric-name">Total Kalimat</div>
          <div class="metric-val">${data.total_sentences.toLocaleString('id-ID')} (${data.avg_sentence_len.toFixed(1)} kata/kal)</div>
        </div>
        <div class="metric-card">
          <div class="metric-name">Burstiness (Variasi Ritme)</div>
          <div class="metric-val">${data.burstiness.toFixed(2)}</div>
        </div>
        <div class="metric-card">
          <div class="metric-name">Variasi Kosakata (MATTR-50)</div>
          <div class="metric-val">${data.ttr.toFixed(2)}</div>
        </div>
        <div class="metric-card">
          <div class="metric-name">Frasa AI vs Penanda Natural</div>
          <div class="metric-val">${data.ai_phrase_hits} AI / ${data.human_slang_hits} ID</div>
        </div>
        <div class="metric-card">
          <div class="metric-name">Jejak Forensik Karakter</div>
          <div class="metric-val">${data.watermark_count} WM / ${data.homoglyph_count} HG</div>
        </div>
      </div>
    </section>

    ${metadataSectionHtml.replace('04. Audit', '03. Audit')}

    <section class="sec">
      <div class="sec-head">
        <h2>04. Temuan Watermark Unicode &amp; Manipulasi Homoglyph</h2>
        <span class="tag">${data.watermark_count + data.homoglyph_count} TEMUAN KRITIS</span>
      </div>
      <div class="sub-grid">
        <div>
          <div class="sub-title">A. Pemindaian Karakter Tersembunyi &amp; Tipografi</div>
          <table class="data-table">
            <thead>
              <tr><th>Karakter</th><th>Kode</th><th>Jml</th><th>Level</th></tr>
            </thead>
            <tbody>${wmRows}</tbody>
          </table>
        </div>
        <div>
          <div class="sub-title">B. Substitusi Homoglyph (Mixed-Script)</div>
          <table class="data-table">
            <thead>
              <tr><th>Aksara Asing</th><th>Kode</th><th>Target</th><th>Jml</th></tr>
            </thead>
            <tbody>${hgRows}</tbody>
          </table>
        </div>
      </div>
    </section>

    <section class="sec">
      <div class="sec-head">
        <h2>05. Daftar Kalimat Terdeteksi (${flaggedSentences.length} dari ${data.sentences.length} Kalimat)</h2>
        <span class="tag">SENTENCE INSPECTOR</span>
      </div>
      <table class="data-table">
        <thead>
          <tr>
            <th style="width:52px">No.</th>
            <th style="width:120px">Status</th>
            <th style="width:230px">Alasan Deteksi</th>
            <th>Kutipan Kalimat</th>
          </tr>
        </thead>
        <tbody>${flaggedRows}</tbody>
      </table>
    </section>

    <footer class="report-footer">
      <span>Dihasilkan secara lokal oleh CEK-AI Forensic Auditor (Rust Engine v0.1)</span>
      <span>SHA-256 Prefix: ${escapeHtml((data.sha256_hash || '').slice(0, 16))}…</span>
    </footer>
  </main>
</body>
</html>`;
}

function exportForensicReport(data, label) {
  const html = generateForensicReportHtml(data, label);
  const blob = new Blob([html], { type: 'text/html;charset=utf-8' });
  const reportFilename = `${getCleanBaseName(label)}_audit_report.html`;

  const previewUrl = URL.createObjectURL(blob);
  const win = window.open(previewUrl, '_blank');
  triggerBlobDownload(blob, reportFilename);

  if (win) {
    setTimeout(() => URL.revokeObjectURL(previewUrl), 60000);
    showToast(`Laporan dibuka & diunduh: ${reportFilename}`);
  } else {
    URL.revokeObjectURL(previewUrl);
    showToast(`Laporan diunduh: ${reportFilename}`);
  }
}