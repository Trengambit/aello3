//! Launching `claude` in an env, and capturing the shared login token.

use crate::config::Plan;
use anyhow::{bail, Context, Result};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// Credentials a launched env must never inherit from the shell (often itself
/// an aello env): auth is the shared token or Claude's own login, nothing else.
const INHERITED: &[&str] = &[
    "CLAUDE_CODE_OAUTH_TOKEN",
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "CLAUDE_CODE_SUBSCRIPTION_TYPE",
    "CLAUDE_CODE_RATE_LIMIT_TIER",
];

pub enum Resume {
    No,
    Latest,
    Id(String),
}

pub struct Launch<'a> {
    pub env: &'a Path,
    pub name: &'a str,
    pub token: Option<&'a str>,
    pub plan: Option<Plan>,
    pub effort: &'a str,
    pub contextdb: &'a Path,
    pub resume: Resume,
    pub prompt: Option<&'a str>,
    pub extra: &'a [String],
}

/// Whether this launch is a one-shot (`-p`) run. aello's own prompt and claude's
/// own `-p`/`--print` after `--` both count: the resume note, the mirror report,
/// the plan question and the update notice all wait for an interactive start.
pub fn headless(prompt: Option<&str>, extra: &[String]) -> bool {
    prompt.is_some() || extra.iter().any(|a| a == "-p" || a == "--print")
}

/// npm installs Claude Code as `claude.cmd` on Windows, which Command can't see.
fn claude_exe() -> std::ffi::OsString {
    #[cfg(windows)]
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for ext in ["exe", "cmd", "bat"] {
                let c = dir.join(format!("claude.{ext}"));
                if c.is_file() {
                    return c.into_os_string();
                }
            }
        }
    }
    "claude".into()
}

pub fn command(l: &Launch) -> Command {
    let mut c = Command::new(claude_exe());
    for k in INHERITED {
        c.env_remove(k);
    }
    c.env("CLAUDE_CONFIG_DIR", l.env);
    c.env("AELLO_CONTEXTDB", l.contextdb);
    // session-start.py leaves the resume note for the next interactive start.
    // `aello run x -- -p ...` is headless as well.
    if headless(l.prompt, l.extra) {
        c.env("AELLO_HEADLESS", "1");
    } else {
        c.env_remove("AELLO_HEADLESS");
    }
    // Idle compaction (Claude Code 2.1.299, server-gated) fires about 54
    // minutes into an idle session so the next prompt doesn't re-send a cold
    // conversation. Its only local knob is this threshold: default 200k
    // tokens, floor 100k.
    c.env("CLAUDE_CODE_IDLE_COMPACT_MIN_TOKENS", "100000");
    // Commits made by the env are attributed to the blueprint.
    let email = format!("{}@aello.local", l.name);
    for (k, v) in [
        ("GIT_AUTHOR_NAME", l.name),
        ("GIT_COMMITTER_NAME", l.name),
        ("GIT_AUTHOR_EMAIL", email.as_str()),
        ("GIT_COMMITTER_EMAIL", email.as_str()),
    ] {
        c.env(k, v);
    }
    if let Some(t) = l.token {
        c.env("CLAUDE_CODE_OAUTH_TOKEN", t);
        // The token can't tell Claude Code the plan; without this it shows
        // "Claude API" and hides tier-gated models.
        if let Some((kind, tier)) = l.plan.and_then(Plan::claude_env) {
            c.env("CLAUDE_CODE_SUBSCRIPTION_TYPE", kind);
            if let Some(t) = tier {
                c.env("CLAUDE_CODE_RATE_LIMIT_TIER", t);
            }
        }
    }
    match &l.resume {
        Resume::No => {}
        Resume::Latest => {
            c.arg("--continue");
        }
        Resume::Id(id) => {
            c.args(["--resume", id]);
        }
    }
    if let Some(p) = l.prompt {
        c.args(["-p", p]);
    }
    // Readable thinking summaries in the transcript (default is empty blocks).
    c.args(["--thinking-display", "summarized"]);
    // Claude Code ignores a top-level `effortLevel` in user settings for Opus 5.5,
    // Sonnet 5.5, Haiku 5.5, Fable 5.2 and newer, and never accepts `max` there;
    // `--effort` applies to the session and accepts every level, including max.
    // (An env CLAUDE_CODE_EFFORT_LEVEL would outrank a skill's own effort, so
    // the flag, not the variable, is what keeps /sync and /handoff at high.)
    c.args(["--effort", l.effort]);
    c.args(l.extra);
    c
}

pub fn launch(l: &Launch) -> Result<i32> {
    let status = command(l)
        .status()
        .context("could not launch 'claude' — is Claude Code installed and on PATH?")?;
    Ok(status.code().unwrap_or(1))
}

/// Run `claude setup-token`, echoing its output live (the auth URL matters on a
/// headless box) but never a line holding the token. None if cancelled.
pub fn capture_setup_token() -> Result<Option<String>> {
    println!("Running 'claude setup-token' — complete the login in your browser...");
    let mut child = Command::new(claude_exe())
        .arg("setup-token")
        .stdin(Stdio::inherit())
        .stderr(Stdio::inherit())
        .stdout(Stdio::piped())
        .spawn()
        .context("could not run 'claude setup-token' — is Claude Code on PATH?")?;
    let mut captured = String::new();
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if line.contains("sk-ant-") {
                println!("<token received — hidden from output>");
            } else {
                println!("{line}");
            }
            captured.push_str(&line);
            captured.push('\n');
        }
    }
    let status = child.wait()?;
    if let Some(t) = extract_token(&captured) {
        return Ok(Some(t));
    }
    if !status.success() {
        bail!("'claude setup-token' failed and printed no token — run it directly to see why");
    }
    print!("Couldn't read the token automatically. Paste it (sk-ant-...), or blank to cancel: ");
    std::io::stdout().flush().ok();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    let t = line.trim();
    if t.is_empty() {
        return Ok(None);
    }
    extract_token(t).map(Some).context("that is not an sk-ant- token — nothing saved")
}

/// The last `sk-ant-…` run of token characters, wherever it starts in its word
/// (quotes and ANSI styling around it are dropped).
fn extract_token(s: &str) -> Option<String> {
    s.split_whitespace()
        .filter_map(|w| w.find("sk-ant-").map(|i| &w[i..]))
        .map(|w| w.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).next().unwrap_or_default())
        .rfind(|w| w.len() > 20)
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn envs(c: &Command) -> Vec<(String, Option<String>)> {
        c.get_envs()
            .map(|(k, v)| (k.to_string_lossy().into(), v.map(|v| v.to_string_lossy().into())))
            .collect()
    }

    #[test]
    fn launch_env_and_args() {
        let l = Launch {
            env: Path::new("/p/.claude-env-dev"),
            name: "dev",
            token: Some("sk-ant-oat01-t"),
            plan: Some(Plan::Max),
            effort: "high",
            contextdb: Path::new("/db"),
            resume: Resume::Latest,
            prompt: None,
            extra: &["--foo".into()],
        };
        let c = command(&l);
        let e = envs(&c);
        let get = |k: &str| e.iter().rev().find(|(n, _)| n == k).and_then(|(_, v)| v.clone());
        assert_eq!(get("CLAUDE_CONFIG_DIR").as_deref(), Some("/p/.claude-env-dev"));
        assert_eq!(get("CLAUDE_CODE_OAUTH_TOKEN").as_deref(), Some("sk-ant-oat01-t"));
        assert_eq!(get("CLAUDE_CODE_RATE_LIMIT_TIER").as_deref(), Some("default_claude_max_5x"));
        assert_eq!(get("GIT_AUTHOR_EMAIL").as_deref(), Some("dev@aello.local"));
        assert_eq!(get("CLAUDE_CODE_IDLE_COMPACT_MIN_TOKENS").as_deref(), Some("100000"));
        assert!(e.contains(&("ANTHROPIC_API_KEY".to_string(), None)));
        let args: Vec<_> = c.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert_eq!(args, ["--continue", "--thinking-display", "summarized", "--effort", "high", "--foo"]);
        // Headless by aello's own -p, or by claude's after `--`.
        assert!(e.contains(&("AELLO_HEADLESS".to_string(), None)));
        for (prompt, extra) in [(Some("hi"), vec![]), (None, vec!["--print".to_string(), "hi".to_string()]), (None, vec!["-p".to_string()])] {
            let e = envs(&command(&Launch { prompt, extra: &extra, resume: Resume::No, ..l }));
            assert!(e.contains(&("AELLO_HEADLESS".to_string(), Some("1".to_string()))), "{prompt:?} {extra:?}");
        }
        // The blueprint's effort is a per-session flag, before anything after `--`.
        let max = command(&Launch { effort: "max", prompt: Some("hi"), resume: Resume::No, extra: &["--model".into(), "sonnet".into()], ..l });
        let args: Vec<_> = max.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert_eq!(args, ["-p", "hi", "--thinking-display", "summarized", "--effort", "max", "--model", "sonnet"]);
        assert!(headless(Some("hi"), &[]) && headless(None, &["-p".into()]) && headless(None, &["--print".into()]));
        assert!(!headless(None, &[]) && !headless(None, &["--model".into(), "opus".into()]));
    }

    #[test]
    fn without_token_inherited_credentials_are_removed() {
        let l = Launch {
            env: Path::new("/e"),
            name: "x",
            token: None,
            plan: Some(Plan::Pro),
            effort: "low",
            contextdb: Path::new("/db"),
            resume: Resume::No,
            prompt: None,
            extra: &[],
        };
        let e = envs(&command(&l));
        for k in INHERITED {
            assert!(e.contains(&(k.to_string(), None)), "{k}");
        }
    }

    #[test]
    fn extracts_last_token() {
        // Built here: a token-shaped literal would trip the repo's own git hooks.
        let (decoy, real) = (format!("sk-ant-{}-DECOY{}", "oat01", "0".repeat(14)), format!("sk-ant-{}-REAL0123456789abcdef", "oat01"));
        let out = format!("early {decoy}\nYour token: \"{real}\".");
        assert_eq!(extract_token(&out).as_deref(), Some(real.as_str()));
        assert!(extract_token("none here").is_none());
    }

    #[test]
    fn extracts_an_ansi_styled_token() {
        let token = ["sk-ant-oat01-", "REAL0123456789abcdef"].concat();
        assert_eq!(extract_token(&format!("\x1b[1m{token}\x1b[22m\n")).as_deref(), Some(token.as_str()));
    }
}
