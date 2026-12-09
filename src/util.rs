//! Small shared helpers: time formatting, sessions, prompts.

use anyhow::{bail, Context, Result};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// "YYYY-MM-DD HH:MM" in UTC (Howard Hinnant's civil_from_days).
pub fn format_utc(t: SystemTime) -> String {
    let secs = t.duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", rem / 3600, rem % 3600 / 60)
}

pub struct Session {
    pub id: String,
    pub modified: SystemTime,
    /// First real user prompt, for the picker.
    pub title: String,
    pub path: PathBuf,
}

/// This env's sessions in this project, newest first.
pub fn sessions(env: &Path, project: &Path) -> Vec<Session> {
    let dir = env.join("projects").join(crate::place::encode_project_path(project));
    let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
    let mut out: Vec<Session> = rd
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension()? != "jsonl" {
                return None;
            }
            Some(Session {
                id: p.file_stem()?.to_string_lossy().into_owned(),
                modified: e.metadata().ok()?.modified().ok()?,
                title: first_prompt(&p).unwrap_or_default(),
                path: p,
            })
        })
        .collect();
    out.sort_by_key(|a| std::cmp::Reverse(a.modified));
    out
}

fn first_prompt(path: &Path) -> Option<String> {
    use std::io::BufRead;
    let f = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    for line in f.lines().map_while(Result::ok).take(200) {
        let v: serde_json::Value = serde_json::from_str(&line).ok()?;
        if v["type"] != "user" || v["isMeta"] == true {
            continue;
        }
        let text = match &v["message"]["content"] {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Array(a) => a.iter().filter_map(|b| b["text"].as_str()).collect(),
            _ => continue,
        };
        let text = text.trim();
        if text.is_empty() || text.starts_with('<') {
            continue;
        }
        return Some(text.lines().next().unwrap_or("").chars().take(80).collect());
    }
    None
}

/// What was said in a transcript, oldest first: (the user said it, text).
/// Only the user's prompts and Claude's replies; tool calls, their results and
/// thinking are left out. Reads the last 16 MB at most: a transcript was
/// measured at 629 MB, and that much of its end held 41 messages.
pub fn conversation(path: &Path) -> Vec<(bool, String)> {
    use std::io::{BufRead, Seek};
    const TAIL: u64 = 16 << 20;
    let Ok(mut f) = std::fs::File::open(path) else { return vec![] };
    let len = f.metadata().map_or(0, |m| m.len());
    if len > TAIL {
        // This lands inside a record; what is left of it does not parse and is skipped.
        let _ = f.seek(std::io::SeekFrom::Start(len - TAIL));
    }
    let mut f = std::io::BufReader::new(f);
    let (mut out, mut line) = (vec![], vec![]);
    loop {
        line.clear();
        if f.read_until(b'\n', &mut line).unwrap_or(0) == 0 {
            return out;
        }
        let Ok(v) = serde_json::from_slice::<serde_json::Value>(&line) else { continue };
        let user = v["type"] == "user";
        if !(user || v["type"] == "assistant") || v["isMeta"] == true || v["isCompactSummary"] == true {
            continue;
        }
        let text = match &v["message"]["content"] {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Array(a) => a.iter().filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("\n"),
            _ => continue,
        };
        let text = match text.trim() {
            // A typed slash command is recorded as markup; so is a local command's output.
            t if user && t.starts_with('<') => match slash_command(t) {
                Some(c) => c,
                None => continue,
            },
            t => t.to_string(),
        };
        if !text.is_empty() {
            out.push((user, text));
        }
    }
}

/// `/sync` or `/note SysAdmin` from the record a typed slash command leaves.
fn slash_command(text: &str) -> Option<String> {
    let tag = |t: &str| Some(text.split_once(&format!("<{t}>"))?.1.split_once(&format!("</{t}>"))?.0.trim());
    Some(format!("{} {}", tag("command-name")?, tag("command-args").unwrap_or("")).trim().to_string())
}

pub fn prompt(label: &str, default: &str) -> Result<String> {
    print!("{label} [{default}]: ");
    std::io::stdout().flush().ok();
    let mut line = String::new();
    if std::io::stdin().read_line(&mut line).context("could not read input")? == 0 {
        bail!("unexpected end of input — run this in an interactive terminal");
    }
    let v = line.trim();
    Ok(if v.is_empty() { default } else { v }.to_string())
}

/// Yes/no, defaulting to no (and to no on a closed stdin).
pub fn confirm(question: &str) -> bool {
    print!("{question} [y/N] ");
    std::io::stdout().flush().ok();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap_or(0) > 0
        && matches!(line.trim().to_lowercase().as_str(), "y" | "yes")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_utc() {
        let t = UNIX_EPOCH + std::time::Duration::from_secs(1_790_917_633);
        assert_eq!(format_utc(t), "2026-10-02 05:07");
        assert_eq!(format_utc(UNIX_EPOCH), "1970-01-01 00:00");
    }

    #[test]
    fn conversation_is_what_the_user_and_claude_said() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.jsonl");
        // The record shapes of a real 2026-11 transcript.
        let records = [
            r#"{"type":"user","isMeta":true,"message":{"role":"user","content":"<local-command-caveat>caveat</local-command-caveat>"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"<command-name>/clear</command-name>\n            <command-message>clear</command-message>\n            <command-args></command-args>"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"<local-command-stdout>cleared</local-command-stdout>"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"<command-message>note</command-message>\n<command-name>/note</command-name>\n<command-args>SysAdmin</command-args>"}}"#,
            r#"{"type":"user","isMeta":true,"message":{"role":"user","content":[{"type":"text","text":"the skill's body"}]}}"#,
            r#"{"type":"user","message":{"role":"user","content":"fix the guard\n"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"thinking","thinking":"hm"}]}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","name":"Bash","input":{"command":"ls"}}]}}"#,
            r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","content":"a.rs"}]}}"#,
            r#"{"type":"api-request-blob","message":{"role":"assistant","content":[{"type":"text","text":"a copy"}]}}"#,
            r#"{"type":"user","isCompactSummary":true,"message":{"role":"user","content":"This session is being continued"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Fixed."}]}}"#,
            r#"{"type":"assistant","message":{"role":"assis"#,
        ];
        std::fs::write(&path, records.join("\n")).unwrap();
        let said = conversation(&path);
        let want = [(true, "/clear"), (true, "/note SysAdmin"), (true, "fix the guard"), (false, "Fixed.")];
        assert_eq!(said, want.map(|(user, text)| (user, text.to_string())));
        assert!(conversation(&dir.path().join("gone.jsonl")).is_empty());

        // Past 16 MB only the end is read, and the record the cut lands in is dropped.
        let big = format!(r#"{{"type":"user","message":{{"role":"user","content":"{}"}}}}"#, "x".repeat(17 << 20));
        std::fs::write(&path, format!("{big}\n{}\n{}\n", records[5], records[11])).unwrap();
        assert_eq!(conversation(&path), [(true, "fix the guard".to_string()), (false, "Fixed.".to_string())]);
    }
}
