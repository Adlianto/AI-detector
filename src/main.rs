use cek_ai::{
    analyze_text_with_raw_bytes, build_docx_bytes, decode_base64, extract_docx_data, AuditRequest,
    ExportDocxRequest,
};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use tiny_http::{Header, Method, Response, Server};

const INDEX_HTML: &str = include_str!("UI/index.html");
const STYLE_CSS: &str = include_str!("UI/style.css");
const APP_JS: &str = include_str!("UI/app.js");

fn respond_static(request: tiny_http::Request, body: &'static str, content_type: &str) {
    let header = Header::from_bytes(&b"Content-Type"[..], content_type.as_bytes()).unwrap();
    let _ = request.respond(Response::from_string(body).with_header(header));
}

fn sanitize_docx_filename(raw: Option<&str>) -> String {
    let base = raw.unwrap_or("dokumen_clean.docx").trim();
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim().replace(' ', "_");
    if trimmed.is_empty() {
        "dokumen_clean.docx".to_string()
    } else if trimmed.to_lowercase().ends_with(".docx") {
        trimmed
    } else {
        format!("{}.docx", trimmed)
    }
}

fn run_web_server() {
    let addr = "127.0.0.1:8080";
    let server = Server::http(addr).expect("Gagal menjalankan server di port 8080");
    let url = format!("http://{}", addr);
    println!("CEK-AI Forensic Auditor aktif di {}", url);

    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd").args(["/C", "start", &url]).spawn();

    for mut request in server.incoming_requests() {
        match (request.method(), request.url()) {
            (&Method::Get, "/") => respond_static(request, INDEX_HTML, "text/html; charset=utf-8"),
            (&Method::Get, "/style.css") => respond_static(request, STYLE_CSS, "text/css; charset=utf-8"),
            (&Method::Get, "/app.js") => respond_static(request, APP_JS, "application/javascript; charset=utf-8"),
            (&Method::Post, "/api/audit") => {
                let mut body = String::new();
                let _ = request.as_reader().read_to_string(&mut body);

                if let Ok(req) = serde_json::from_str::<AuditRequest>(&body) {
                    let mode = req.mode.as_deref().unwrap_or("fiksi");
                    let result = if req.is_docx_base64 {
                        let bytes = decode_base64(&req.content).unwrap_or_default();
                        match extract_docx_data(&bytes) {
                            Ok((text, meta)) => analyze_text_with_raw_bytes(
                                &text,
                                Some(text.clone()),
                                mode,
                                Some(meta),
                                Some(&bytes),
                            ),
                            Err(_) => analyze_text_with_raw_bytes(
                                "",
                                Some(String::new()),
                                mode,
                                None,
                                Some(&bytes),
                            ),
                        }
                    } else {
                        analyze_text_with_raw_bytes(
                            &req.content,
                            None,
                            mode,
                            None,
                            Some(req.content.as_bytes()),
                        )
                    };

                    let json = serde_json::to_string(&result).unwrap();
                    let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
                    let _ = request.respond(Response::from_string(json).with_header(header));
                } else {
                    let _ = request.respond(Response::from_string("Bad Request").with_status_code(400));
                }
            }
            (&Method::Post, "/api/export-docx") => {
                let mut body = String::new();
                let _ = request.as_reader().read_to_string(&mut body);

                let (text_content, fname) = match serde_json::from_str::<ExportDocxRequest>(&body) {
                    Ok(req) => (req.content, sanitize_docx_filename(req.filename.as_deref())),
                    Err(_) => (body, "dokumen_clean.docx".to_string()),
                };

                match build_docx_bytes(&text_content) {
                    Ok(docx_bytes) => {
                        let ct_header = Header::from_bytes(
                            &b"Content-Type"[..],
                            &b"application/vnd.openxmlformats-officedocument.wordprocessingml.document"[..],
                        )
                        .unwrap();
                        let cd_val = format!("attachment; filename=\"{}\"", fname);
                        let cd_header = Header::from_bytes(&b"Content-Disposition"[..], cd_val.as_bytes()).unwrap();
                        let _ = request.respond(
                            Response::from_data(docx_bytes)
                                .with_header(ct_header)
                                .with_header(cd_header),
                        );
                    }
                    Err(_) => {
                        let _ = request.respond(
                            Response::from_string("Gagal membuat arsip .docx").with_status_code(500),
                        );
                    }
                }
            }
            _ => {
                let _ = request.respond(Response::from_string("Not Found").with_status_code(404));
            }
        }
    }
}

fn parse_cli_args(args: &[String]) -> Option<(String, String)> {
    let mut file_path: Option<String> = None;
    let mut mode = "fiksi".to_string();
    let mut i = 1;

    while i < args.len() {
        let arg = &args[i];
        if arg == "--mode" || arg == "-m" {
            if i + 1 < args.len() {
                mode = args[i + 1].to_lowercase();
                i += 2;
                continue;
            }
        } else if let Some(val) = arg.strip_prefix("--mode=") {
            mode = val.to_lowercase();
            i += 1;
            continue;
        } else if !arg.starts_with('-') && file_path.is_none() {
            file_path = Some(arg.clone());
        }
        i += 1;
    }

    file_path.map(|p| (p, mode))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Some((path_str, mode)) = parse_cli_args(&args) {
        let path = Path::new(&path_str);
        let bytes = fs::read(path).expect("Gagal membaca file");
        let (text, meta) = match path.extension().and_then(|s| s.to_str()) {
            Some("docx") => {
                let (t, m) = extract_docx_data(&bytes).expect("Gagal parsing .docx");
                (t, Some(m))
            }
            _ => (String::from_utf8_lossy(&bytes).to_string(), None),
        };
        let res = analyze_text_with_raw_bytes(&text, None, &mode, meta, Some(&bytes));
        println!(
            "[MODE: {}] AI SCORE: {:.1}% AI | {:.1}% HUMAN | Watermark: {} | Homoglyph: {}",
            res.mode,
            res.ai_probability,
            100.0 - res.ai_probability,
            res.watermark_count,
            res.homoglyph_count
        );
        println!("SHA-256 : {} ({} bytes)", res.sha256_hash, res.byte_size);
        if let Some(m) = res.metadata {
            println!("METADATA: {} ({})", m.editing_verdict, m.editing_note);
        }
    } else {
        run_web_server();
    }
}
