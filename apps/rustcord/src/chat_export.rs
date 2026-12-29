//! One-click Chat & DM Exporter for AirCord: exports loaded messages in any
//! channel or DM into standalone dark-mode `.html`, `.md` (Markdown), or
//! `.json` files in `~/Downloads/AirCord-Exports/`.

use discord::model::Message;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    Html,
    Markdown,
    Json,
}

impl ExportFormat {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Markdown => "md",
            Self::Json => "json",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Html => "Dark HTML (.html)",
            Self::Markdown => "Markdown (.md)",
            Self::Json => "JSON (.json)",
        }
    }
}

fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn render_export(channel_name: &str, messages: &[Message], format: ExportFormat) -> Result<String, String> {
    match format {
        ExportFormat::Json => {
            let rows: Vec<serde_json::Value> = messages
                .iter()
                .map(|m| {
                    serde_json::json!({
                        "id": m.id.0.to_string(),
                        "author": m.author.username,
                        "author_id": m.author.id.0.to_string(),
                        "timestamp": m.timestamp,
                        "content": m.content,
                        "attachments": m.attachments.iter().map(|a| serde_json::json!({
                            "filename": a.filename,
                            "url": a.url,
                            "size": a.size,
                        })).collect::<Vec<_>>(),
                    })
                })
                .collect();
            let payload = serde_json::json!({
                "exporter": "AirCord",
                "channel": channel_name,
                "count": rows.len(),
                "messages": rows,
            });
            serde_json::to_string_pretty(&payload).map_err(|e| format!("JSON export failed: {e}"))
        }
        ExportFormat::Markdown => {
            let mut out = format!("# {channel_name}\n\n_Exported by AirCord ({} messages)_\n\n---\n\n", messages.len());
            for m in messages {
                let author = m.author.global_name.as_deref().unwrap_or(&m.author.username);
                out.push_str(&format!("### {author} (`@{}`) — `{}`\n\n", m.author.username, m.timestamp));
                if !m.content.is_empty() {
                    out.push_str(&m.content);
                    out.push_str("\n\n");
                }
                for a in &m.attachments {
                    out.push_str(&format!("- Attachment: [{}]({})\n", a.filename, a.url));
                }
                if !m.attachments.is_empty() {
                    out.push('\n');
                }
            }
            Ok(out)
        }
        ExportFormat::Html => {
            let title = html_escape(channel_name);
            let mut out = format!(
                "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>{title} — AirCord Export</title>\
                 <style>body{{background:#121214;color:#f2f3f5;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Inter,sans-serif;max-width:860px;margin:32px auto;padding:0 20px;line-height:1.5}}\
                 h1{{font-size:22px;margin-bottom:4px}} .meta{{color:#949ba4;font-size:13px;margin-bottom:24px}}\
                 .msg{{padding:10px 14px;border-radius:8px;margin-bottom:8px;background:#1a1a1e;border:1px solid #2a2a30}}\
                 .hdr{{display:flex;gap:10px;align-items:baseline;margin-bottom:4px}} .author{{font-weight:600;color:#ffffff}}\
                 .ts{{color:#949ba4;font-size:12px}} .body{{white-space:pre-wrap;word-break:break-word}}\
                 .att a{{color:#f04e23;text-decoration:none;font-size:13px}}</style></head><body>\
                 <h1>{title}</h1><div class=\"meta\">Exported by AirCord · {} messages</div>\n",
                messages.len()
            );
            for m in messages {
                let author = html_escape(m.author.global_name.as_deref().unwrap_or(&m.author.username));
                let ts = html_escape(&m.timestamp);
                let body = html_escape(&m.content);
                out.push_str(&format!(
                    "<div class=\"msg\"><div class=\"hdr\"><span class=\"author\">{author}</span><span class=\"ts\">{ts}</span></div><div class=\"body\">{body}</div>"
                ));
                for a in &m.attachments {
                    let fname = html_escape(&a.filename);
                    let url = html_escape(&a.url);
                    out.push_str(&format!("<div class=\"att\"><a href=\"{url}\" target=\"_blank\" rel=\"noopener\">📎 {fname}</a></div>"));
                }
                out.push_str("</div>\n");
            }
            out.push_str("</body></html>\n");
            Ok(out)
        }
    }
}

pub fn export_dir() -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    match home {
        Some(h) => h.join("Downloads").join("AirCord-Exports"),
        None => PathBuf::from("AirCord-Exports"),
    }
}

pub fn write_export(channel_name: &str, messages: &[Message], format: ExportFormat) -> Result<PathBuf, String> {
    let dir = export_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create export folder: {e}"))?;
    let safe: String = channel_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .take(48)
        .collect();
    let slug = if safe.is_empty() { "chat".to_string() } else { safe };
    let ts = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let path = dir.join(format!("{slug}-{ts}.{}", format.ext()));
    let content = render_export(channel_name, messages, format)?;
    std::fs::write(&path, content).map_err(|e| format!("Could not write export file: {e}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use discord::model::{Id, User};

    #[test]
    fn exports_valid_html_markdown_and_json_with_escaping() {
        let m = Message {
            id: Id(100),
            author: User { id: Id(1), username: "revan".into(), global_name: Some("Revan <Admin>".into()), ..Default::default() },
            content: "Hello <script>alert(1)</script> & friends".into(),
            timestamp: "2026-12-29T10:00:00Z".into(),
            ..Default::default()
        };
        let html = render_export("general", &[m.clone()], ExportFormat::Html).unwrap();
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(html.contains("Revan &lt;Admin&gt;"));
        assert!(!html.contains("<script>"));

        let md = render_export("general", &[m.clone()], ExportFormat::Markdown).unwrap();
        assert!(md.contains("# general"));
        assert!(md.contains("Hello <script>alert(1)</script> & friends"));

        let json_str = render_export("general", &[m], ExportFormat::Json).unwrap();
        let val: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(val["count"], 1);
        assert_eq!(val["messages"][0]["author"], "revan");
    }
}
