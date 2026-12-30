//! `aello search` and `aello prune`: read and trim the session archive the
//! SessionEnd hook writes to contextdb, `<db>/<project>/<env>/<stamp>_<sid8>_*`
//! with `<stamp>` as `YYYYMMDD_HHMMSS` in UTC.

use crate::util;
use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

/// One archived file or dir: `_transcript.jsonl`, `_end.jsonl` or `_subagents/`.
struct Entry {
    project: String,
    env: String,
    /// `YYYYMMDD_HHMMSS_<sid8>`: what the files of one session share.
    session: String,
    path: PathBuf,
}

fn entries(db: &Path) -> Vec<Entry> {
    // Real folders only: a link would lead `aello prune` out of the archive.
    let dirs = |p: &Path| {
        std::fs::read_dir(p).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).collect::<Vec<_>>()
    };
    let name_of = |e: &std::fs::DirEntry| e.file_name().to_string_lossy().into_owned();
    let mut out = vec![];
    for project in dirs(db) {
        for env in dirs(&project.path()) {
            for e in std::fs::read_dir(env.path()).into_iter().flatten().flatten() {
                let name = name_of(&e);
                let b = name.as_bytes();
                let stamped = b.len() > 16 && b[8] == b'_' && b[15] == b'_' && b[..8].iter().chain(&b[9..15]).all(u8::is_ascii_digit);
                let Some((sid, kind)) = stamped.then(|| name[16..].split_once('_')).flatten() else { continue };
                // The three the SessionEnd hook writes: any other stamped file here is the user's.
                if !matches!(kind, "transcript.jsonl" | "end.jsonl" | "subagents") {
                    continue;
                }
                out.push(Entry { project: name_of(&project), env: name_of(&env), session: format!("{}{sid}", &name[..16]), path: e.path() });
            }
        }
    }
    out
}

/// `2026-11-06 07:38` from a session's stamp.
fn when(session: &str) -> String {
    format!("{}-{}-{} {}:{}", &session[..4], &session[4..6], &session[6..8], &session[9..11], &session[11..13])
}

/// "1 hit", "4 hits".
fn count(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// `aello search <text>`: every archived transcript that holds the text, newest first.
pub fn search(db: &Path, text: &str) -> Result<()> {
    let needle = text.to_lowercase();
    if needle.trim().is_empty() {
        bail!("nothing to search for");
    }
    // A reader that closes early (`| head`) is an error, not a panic.
    let mut out = std::io::stdout().lock();
    let mut transcripts: Vec<Entry> = entries(db).into_iter().filter(|e| e.path.to_string_lossy().ends_with("_transcript.jsonl")).collect();
    if transcripts.is_empty() {
        writeln!(out, "No archived transcripts under {}.", db.display())?;
        return Ok(());
    }
    transcripts.sort_by(|a, b| b.session.cmp(&a.session));
    let (mut hits, mut matched) = (0, 0);
    for t in &transcripts {
        // One transcript that cannot be opened must not hide the hits in the others.
        let found = match hits_in(&t.path, &needle) {
            Ok(found) => found,
            Err(e) => {
                eprintln!("note: {e:#}; skipped");
                continue;
            }
        };
        if found.is_empty() {
            continue;
        }
        hits += found.len();
        matched += 1;
        writeln!(out, "{}  {}/{}  {}  {}", when(&t.session), t.project, t.env, &t.session[16..], count(found.len(), "hit"))?;
        for (who, snippet) in found.iter().take(3) {
            writeln!(out, "  {who}: {snippet}")?;
        }
        writeln!(out, "  {}", t.path.display())?;
    }
    let of = format!("{} under {}", count(transcripts.len(), "archived transcript"), db.display());
    match hits {
        0 => writeln!(out, "No match for \"{text}\" in {of}."),
        _ => writeln!(out, "\n{} in {matched} of {of}.", count(hits, "hit")),
    }?;
    Ok(())
}

/// Who said it and the text around the match, for every message block of a transcript that holds `needle`.
fn hits_in(path: &Path, needle: &str) -> Result<Vec<(&'static str, String)>> {
    // The needle as it reads inside a JSON string, so most lines are skipped unparsed.
    let raw = serde_json::to_string(needle)?;
    let raw = &raw[1..raw.len() - 1];
    let mut f = std::io::BufReader::new(std::fs::File::open(path).with_context(|| format!("could not read {}", path.display()))?);
    let (mut out, mut line) = (vec![], vec![]);
    loop {
        line.clear();
        if f.read_until(b'\n', &mut line)? == 0 {
            return Ok(out);
        }
        let text = String::from_utf8_lossy(&line);
        if !text.to_lowercase().contains(raw) {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
        out.extend(spoken(&v).into_iter().filter_map(|(who, said)| Some((who, snippet(&said, needle)?))));
    }
}

/// The texts of one transcript record: (who, text) per message block.
fn spoken(v: &Value) -> Vec<(&'static str, String)> {
    let who = if v["type"] == "user" { "user" } else { "claude" };
    // A tool result is a string or a list of text blocks.
    let text_of = |c: &Value| match c {
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("\n"),
        Value::Object(o) => o.values().map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string)).collect::<Vec<_>>().join("\n"),
        other => other.to_string(),
    };
    match &v["message"]["content"] {
        Value::String(s) => vec![(who, s.clone())],
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|b| match b["type"].as_str()? {
                "text" => Some((who, b["text"].as_str()?.to_string())),
                "thinking" => Some(("thinking", b["thinking"].as_str()?.to_string())),
                "tool_use" => {
                    let mut parts = vec![];
                    match &b["input"] {
                        // Top-level keys are not searchable text (only values were, and the shape of
                        // a command snippet is a contract); nested objects keep their keys below.
                        Value::Object(o) => o.values().for_each(|x| input_text(x, &mut parts, true)),
                        other => input_text(other, &mut parts, false),
                    }
                    Some(("tool", parts.join("\n")))
                }
                "tool_result" => Some(("result", text_of(&b["content"]))),
                _ => None,
            })
            .collect(),
        _ => vec![],
    }
}

/// A tool call's input, nested, as text to search: object keys (so `old_string` matches) and string
/// values as written, not as re-escaped JSON, so quotes and backslashes (Windows paths) inside a
/// nested edit match like a top-level value does. `keys` is false only for a top-level non-object.
fn input_text(v: &Value, out: &mut Vec<String>, keys: bool) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|x| input_text(x, out, true)),
        Value::Object(o) => {
            for (k, x) in o {
                if keys {
                    out.push(k.clone());
                }
                input_text(x, out, true);
            }
        }
        other => out.push(other.to_string()),
    }
}

/// About 60 characters either side of the first match, on one line; None without a match.
fn snippet(said: &str, needle: &str) -> Option<String> {
    let lower = said.to_lowercase();
    let at = lower.find(needle)?;
    // Lowercasing can change a text's length; the cut is then made in the lowered copy.
    let src = if lower.len() == said.len() { said } else { &lower };
    let (mut from, mut to) = (at.saturating_sub(60), (at + needle.len() + 60).min(src.len()));
    while !src.is_char_boundary(from) {
        from -= 1;
    }
    while !src.is_char_boundary(to) {
        to += 1;
    }
    let (head, tail) = (if from > 0 { "..." } else { "" }, if to < src.len() { "..." } else { "" });
    Some(format!("{head}{}{tail}", src[from..to].split_whitespace().collect::<Vec<_>>().join(" ")))
}

fn size(p: &Path) -> u64 {
    match std::fs::symlink_metadata(p) {
        Ok(m) if m.is_dir() => std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| size(&e.path())).sum(),
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

/// `aello prune <days>`: delete the archived sessions older than that. Claude
/// Code's own transcripts, which `--resume` reads, are not in contextdb.
pub fn prune(db: &Path, days: u64, yes: bool) -> Result<()> {
    let all = entries(db);
    let sessions = |es: &[&Entry]| es.iter().map(|e| (&e.project, &e.env, &e.session)).collect::<std::collections::BTreeSet<_>>().len();
    let Some(oldest) = all.iter().map(|e| &e.session).min() else {
        println!("No archived sessions under {}.", db.display());
        return Ok(());
    };
    // `YYYYMMDD_HHMM`, as a session's stamp starts; no cutoff means nothing is that old.
    let cutoff = std::time::SystemTime::now().checked_sub(std::time::Duration::from_secs(days.saturating_mul(86_400))).map(|t| {
        let f = util::format_utc(t);
        format!("{}{}{}_{}{}", &f[..4], &f[5..7], &f[8..10], &f[11..13], &f[14..16])
    });
    let old: Vec<&Entry> = all.iter().filter(|e| cutoff.as_deref().is_some_and(|c| &e.session[..13] < c)).collect();
    let total = count(sessions(&all.iter().collect::<Vec<_>>()), "archived session");
    if old.is_empty() {
        println!("Nothing older than {days} days among the {total} under {} (the oldest is from {}).", db.display(), &when(oldest)[..10]);
        return Ok(());
    }
    let n = count(sessions(&old), "session");
    let mb = old.iter().map(|e| size(&e.path)).sum::<u64>() as f64 / 1_048_576.0;
    println!("{total} under {}; {n} older than {days} days ({mb:.1} MB, the oldest from {}).", db.display(), &when(oldest)[..10]);
    if !yes && !util::confirm(&format!("Delete those {n}? They cannot be brought back.")) {
        println!("Cancelled.");
        return Ok(());
    }
    for e in &old {
        let gone = if e.path.is_dir() { std::fs::remove_dir_all(&e.path) } else { std::fs::remove_file(&e.path) };
        gone.with_context(|| format!("could not delete {}", e.path.display()))?;
        // The env's and the project's dir go once they are empty.
        for dir in e.path.ancestors().skip(1).take(2) {
            let _ = std::fs::remove_dir(dir);
        }
    }
    println!("Deleted {n} ({mb:.1} MB).");
    Ok(())
}
