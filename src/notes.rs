//! Cross-env notes: `aello note <Env>...` appends stdin to each target's
//! `<Env>.NOTE.md` inbox at that env's project root.
//!
//! Done in code because the model, told to append, still overwrote unread
//! inboxes and wrote to typo'd env names. Targets resolve against config
//! (case-insensitive), then to a project via the placement registry
//! (`placements.json`, written on every `aello run`) or a search of home.

use crate::config;
use crate::place::{env_dir, ENV_PREFIX};
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

type Registry = BTreeMap<String, Vec<PathBuf>>;

/// One JSON line per delivered note.
pub fn log_path() -> Result<PathBuf> {
    Ok(config::config_dir()?.join("notes.jsonl"))
}

fn log_delivery(from: &str, to: &str, path: &Path, heading: &str) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let line = serde_json::json!({"at": now, "from": from, "to": to, "path": path, "heading": heading});
    if let Ok(p) = log_path() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
            let _ = writeln!(f, "{line}");
        }
    }
}

fn registry_path() -> Result<PathBuf> {
    Ok(config::config_dir()?.join("placements.json"))
}

fn load_registry() -> Registry {
    registry_path()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Run `change` on the registry under a cross-process advisory lock, then save:
/// load, change and write are one step, so two parallel `aello run`s cannot
/// both add their project and then overwrite each other. The rename in
/// `save_registry` keeps the file whole; this lock keeps the read-modify-write
/// whole. It is a separate file because the registry itself is replaced by
/// rename (a lock on the old file would guard nothing). Best effort, like the
/// rest of the registry: when the lock cannot be opened the change still runs.
fn with_registry(change: impl FnOnce(&mut Registry)) {
    let Ok(path) = registry_path() else { return };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("json.lock"))
        .ok()
        .and_then(|f| fs2::FileExt::lock_exclusive(&f).ok().map(|()| f));
    let mut reg = load_registry();
    change(&mut reg);
    save_registry(&reg);
    // Closing the file releases the lock; this also happens when `change` panics.
    drop(lock);
}

/// Written beside and renamed over, so a parallel run never reads a half-written registry. Best effort.
fn save_registry(reg: &Registry) {
    let (Ok(path), Ok(text)) = (registry_path(), serde_json::to_string_pretty(reg)) else { return };
    // A registry that does not parse is left alone, like every file aello cannot read.
    if std::fs::read_to_string(&path).is_ok_and(|t| !t.trim().is_empty() && serde_json::from_str::<Registry>(&t).is_err()) {
        eprintln!(
            "note: {} cannot be read as a placements list and is left as it is: fix or delete it. Meanwhile placements are not \
             recorded, and a blueprint with a --mirror-dir takes every project for its mirror's owner",
            path.display()
        );
        return;
    }
    let tmp = path.with_extension(format!("json.{}", std::process::id()));
    if std::fs::write(&tmp, text).is_err() || std::fs::rename(&tmp, &path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

/// Remember that `name` is placed in `project`. Best effort.
pub fn record_placement(name: &str, project: &Path) {
    with_registry(|reg| {
        let paths = reg.entry(name.to_string()).or_default();
        if !paths.iter().any(|p| p == project) {
            paths.push(project.to_path_buf());
        }
    });
}

/// Projects `name` was run in that no longer hold its env: where a moved project came from.
pub fn former_placements(name: &str) -> Vec<PathBuf> {
    load_registry().remove(name).unwrap_or_default().into_iter().filter(|p| !env_dir(p, name).is_dir()).collect()
}

/// The project that ran `name` first on this machine, of those still holding its env.
pub fn first_placement(name: &str) -> Option<PathBuf> {
    load_registry().remove(name).unwrap_or_default().into_iter().find(|p| env_dir(p, name).is_dir())
}

/// A moved project keeps its place in the order, so it still comes first where it did.
pub fn moved_placement(name: &str, from: &Path, to: &Path) {
    with_registry(|reg| {
        let Some(paths) = reg.get_mut(name) else { return };
        paths.retain(|p| p != to);
        for p in paths.iter_mut().filter(|p| *p == from) {
            *p = to.to_path_buf();
        }
    });
}

/// `aello edit --rename`: the registry follows the blueprint's new name.
pub fn rename_placements(old: &str, new: &str) {
    with_registry(|reg| {
        let Some(paths) = reg.remove(old) else { return };
        reg.entry(new.to_string()).or_default().extend(paths);
    });
}

/// `aello remove`: the registry forgets the blueprint.
pub fn forget_placements(name: &str) {
    with_registry(|reg| {
        reg.remove(name);
    });
}

/// Every project holding `.claude-env-<name>`, here first. An env the registry
/// has never seen (placed by 0.2), or whose registered projects are all gone
/// (moved), is searched for under home, and what the search finds is recorded.
/// A registered project that is gone stays registered: it may only be away (a
/// drive not mounted), and a rename must still reach it when it is back.
pub fn placements(name: &str, here: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> =
        load_registry().remove(name).unwrap_or_default().into_iter().filter(|p| env_dir(p, name).is_dir()).collect();
    if out.is_empty() && !env_dir(here, name).is_dir() {
        if let Some(home) = config::home_dir() {
            search(&home, &format!("{ENV_PREFIX}{name}"), 4, &mut out);
        }
        for p in &out {
            record_placement(name, p);
        }
    }
    // One project under two spellings is one, as in `locate`.
    let mut out: Vec<PathBuf> = out.into_iter().map(|p| config::project_path(&p).unwrap_or(p)).collect();
    out.sort();
    out.dedup();
    out.retain(|p| p != here);
    out.insert(0, here.to_path_buf());
    out.retain(|p| env_dir(p, name).is_dir());
    out
}

/// Every project holding `.claude-env-<name>`: here, registered, or found under home.
/// Here alone only when it is the sending session's own project; a sender
/// elsewhere (ssh, a timer in home) sees every placement and must pick one.
fn locate(name: &str, here: &Path) -> Vec<PathBuf> {
    let held_here = env_dir(here, name).is_dir();
    let session = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
    // The session's own project is the env dir's parent. A session that has `cd`'d into a
    // subdirectory still belongs to that project, so compare the env's parent, not the cwd.
    let session_project = session
        .as_deref()
        .filter(|env| env.file_name().and_then(|f| f.to_str()).is_some_and(|f| f.starts_with(ENV_PREFIX)))
        .and_then(Path::parent);
    if let Some(project) = session_project {
        if env_dir(project, name).is_dir() {
            return vec![project.to_path_buf()];
        }
    }
    let mut found: Vec<PathBuf> =
        load_registry().remove(name).unwrap_or_default().into_iter().filter(|p| env_dir(p, name).is_dir()).collect();
    if found.is_empty() {
        if let Some(home) = config::home_dir() {
            search(&home, &format!("{ENV_PREFIX}{name}"), 4, &mut found);
        }
        for p in &found {
            record_placement(name, p);
        }
    }
    // One project under two spellings (a `--project` 0.3 kept as typed, a symlinked home) is one.
    let mut found: Vec<PathBuf> = found.into_iter().map(|p| config::project_path(&p).unwrap_or(p)).collect();
    found.sort();
    found.dedup();
    if held_here && !found.iter().any(|p| p == here) {
        found.push(here.to_path_buf());
    }
    found
}

fn search(dir: &Path, target: &str, depth: u32, found: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if !ft.is_dir() {
            continue;
        }
        let fname = e.file_name();
        let fname = fname.to_string_lossy();
        if fname == target {
            found.push(dir.to_path_buf());
        } else if depth > 0 && !fname.starts_with('.') && !matches!(&*fname, "node_modules" | "target") {
            search(&e.path(), target, depth - 1, found);
        }
    }
}

/// Resolve user-typed names to blueprint names, or fail listing candidates.
fn resolve_names(cfg: &config::Config, typed: &[String]) -> Result<Vec<String>> {
    typed
        .iter()
        .map(|t| {
            if let Some(n) = cfg.find_name_conflict(t) {
                return Ok(n.to_string());
            }
            let norm = |s: &str| s.to_lowercase().replace(['-', '_'], "");
            let close: Vec<&str> = cfg
                .blueprints
                .iter()
                .map(|b| b.name.as_str())
                .filter(|n| norm(n).contains(&norm(t)) || norm(t).contains(&norm(n)))
                .collect();
            let all: Vec<&str> = cfg.blueprints.iter().map(|b| b.name.as_str()).collect();
            bail!(
                "no env named '{t}'. {}",
                if all.is_empty() {
                    "No blueprints yet.".to_string()
                } else if close.is_empty() {
                    format!("Known: {}", all.join(", "))
                } else {
                    format!("Did you mean: {}?", close.join(", "))
                }
            )
        })
        .collect()
}

pub fn cmd_note(targets: Vec<String>, from: Option<String>, project: Option<PathBuf>) -> Result<()> {
    let cfg = config::load()?;
    let (local, remote) = split_targets(&cfg, &targets)?;
    let signed = from.is_some();
    let from = match from {
        Some(f) => f,
        None => std::env::var("CLAUDE_CONFIG_DIR")
            .ok()
            .and_then(|d| Path::new(&d).file_name()?.to_str()?.strip_prefix(ENV_PREFIX).map(str::to_string))
            .unwrap_or_else(|| "user".into()),
    };
    let names = resolve_names(&cfg, &local)?;
    let here = std::env::current_dir()?;

    let mut roots = vec![];
    for name in &names {
        let root = match &project {
            Some(p) => config::project_path(p)?,
            None => match locate(name, &here).as_slice() {
                [one] => one.clone(),
                [] => bail!("'{name}' isn't placed anywhere aello can find — pass --project <dir>"),
                many => bail!(
                    "'{name}' is placed in several projects — pass --project with one of:\n  {}",
                    many.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n  ")
                ),
            },
        };
        // A cloned repo can hold the inbox as a link to any file the user can write.
        // Checked before anything is written, so sending again delivers each note once.
        let path = root.join(format!("{name}.NOTE.md"));
        if std::fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
            bail!("{} is a symlink — not appending through it; delete it and send again", path.display());
        }
        roots.push((name, root));
    }

    let mut body = String::new();
    std::io::stdin().read_to_string(&mut body).context("could not read the note from stdin")?;
    // PowerShell 5.1 prepends a BOM on every native pipe.
    let body = body.trim_start_matches('\u{feff}').trim();
    if body.is_empty() {
        bail!("empty note — pipe the text in on stdin");
    }

    let stamp = crate::util::format_utc(std::time::SystemTime::now());
    let mut delivered: Vec<String> = vec![];
    // What arrived stays arrived: a retry that names it again delivers it twice.
    let sent = |delivered: &[String]| match delivered {
        [] => String::new(),
        d => format!("; already delivered to {}: send again without them", d.join(", ")),
    };
    for (name, root) in roots {
        let path = root.join(format!("{name}.NOTE.md"));
        let new = !path.exists();
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .with_context(|| format!("could not open {}{}", path.display(), sent(&delivered)))?;
        let mut entry = String::new();
        if new {
            entry.push_str(&format!("> Inbox for {name}. Notes stack below; read them with /note-read.\n\n"));
        } else {
            entry.push_str("\n---\n\n");
        }
        let heading = format!("## from {from} — {stamp} UTC");
        entry.push_str(&format!("{heading}\n\n{body}\n"));
        f.write_all(entry.as_bytes()).with_context(|| format!("could not append to {}{}", path.display(), sent(&delivered)))?;
        log_delivery(&from, name, &path, &heading);
        println!("{name}: {}", path.display());
        delivered.push(name.to_string());
    }

    for (env, machine, route) in remote {
        let from = if signed { from.clone() } else { format!("{from}@{}", cfg.machine.as_deref().unwrap_or_default()) };
        let argv = route_argv(&route, &env, &from);
        let mut child = std::process::Command::new(&argv[0])
            .args(&argv[1..])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| anyhow::anyhow!("could not run the route to {machine}: {}: {e}{}", argv.join(" "), sent(&delivered)))?;
        // A route that exits before reading breaks the pipe; its exit status is the error worth reporting.
        let wrote = child.stdin.take().expect("piped").write_all(format!("{body}\n").as_bytes());
        let status = child.wait()?;
        if !status.success() {
            bail!("{env}@{machine}: the route `{}` failed ({status}){}", argv.join(" "), sent(&delivered));
        }
        // Not `.context()`: main would still find the BrokenPipe in it and exit 0.
        wrote.map_err(|e| anyhow::anyhow!("{env}@{machine}: the route `{}` exited without reading the note ({e}){}", argv.join(" "), sent(&delivered)))?;
        println!("{env}@{machine}: accepted by `{}`", argv.join(" "));
        delivered.push(format!("{env}@{machine}"));
    }
    Ok(())
}

/// `<Env>@<machine>` goes along that machine's route; a bare name, or this machine's, stays local.
#[allow(clippy::type_complexity)]
fn split_targets(cfg: &config::Config, typed: &[String]) -> Result<(Vec<String>, Vec<(String, String, String)>)> {
    let (mut local, mut remote) = (vec![], vec![]);
    for t in typed {
        let Some((env, machine)) = t.split_once('@') else {
            local.push(t.clone());
            continue;
        };
        if cfg.machine.as_deref().is_some_and(|m| m.eq_ignore_ascii_case(machine)) {
            local.push(env.to_string());
            continue;
        }
        let Some((name, route)) = cfg.machines.iter().find(|(m, _)| m.eq_ignore_ascii_case(machine)) else {
            let known: Vec<&str> = cfg.machines.keys().map(String::as_str).collect();
            bail!(
                "no route to machine '{machine}'. {}",
                if known.is_empty() {
                    format!("Add one: aello config machines.{machine}.note \"<command using {{env}} and {{from}}>\"")
                } else {
                    format!("Known: {}", known.join(", "))
                }
            );
        };
        if cfg.machine.is_none() {
            bail!("set this machine's name first, so the far end can answer: aello config machine <name>");
        }
        if route.note.trim().is_empty() {
            bail!("the route to machine '{name}' is empty — set it with: aello config machines.{name}.note \"<command using {{env}} and {{from}}>\"");
        }
        config::validate_name(env)?;
        remote.push((env.to_string(), name.clone(), route.note.clone()));
    }
    Ok((local, remote))
}

fn route_argv(route: &str, env: &str, from: &str) -> Vec<String> {
    route.split_whitespace().map(|w| w.replace("{env}", env).replace("{from}", from)).collect()
}

/// `aello note --take`: move `<me>.NOTE.md` into the env's `inbox/` before it is read, so a note
/// arriving meanwhile starts a fresh file. Prints the new path, or `inbox empty`.
pub fn cmd_take(project: Option<PathBuf>) -> Result<()> {
    let env = PathBuf::from(std::env::var_os("CLAUDE_CONFIG_DIR").context("--take runs inside an aello session")?);
    let me = env
        .file_name()
        .and_then(|f| f.to_str())
        .and_then(|f| f.strip_prefix(ENV_PREFIX))
        .context("CLAUDE_CONFIG_DIR is not an aello env dir")?
        .to_string();
    let root = match project {
        Some(p) => p,
        None => env.parent().context("env dir has no parent")?.to_path_buf(),
    };
    let stamp: String = crate::util::format_utc(std::time::SystemTime::now()).chars().filter(|c| c.is_ascii_digit()).collect();
    match take_inbox(&root, &env, &me, &stamp)? {
        Some(p) => println!("{}", p.display()),
        None => println!("inbox empty"),
    }
    Ok(())
}

/// Rename `<root>/<me>.NOTE.md` to `<env>/inbox/<date>-<time>.md`; None when there is no inbox.
fn take_inbox(root: &Path, env: &Path, me: &str, stamp: &str) -> Result<Option<PathBuf>> {
    let inbox = root.join(format!("{me}.NOTE.md"));
    if !inbox.exists() {
        return Ok(None);
    }
    if std::fs::symlink_metadata(&inbox).is_ok_and(|m| m.file_type().is_symlink()) {
        bail!("{} is a symlink — not taking it; delete it", inbox.display());
    }
    let dir = env.join("inbox");
    std::fs::create_dir_all(&dir)?;
    let (date, time) = stamp.split_at(8);
    let mut dest = dir.join(format!("{date}-{time}.md"));
    for n in 2.. {
        if !dest.exists() {
            break;
        }
        dest = dir.join(format!("{date}-{time}-{n}.md"));
    }
    std::fs::rename(&inbox, &dest).with_context(|| format!("could not move {} to {}", inbox.display(), dest.display()))?;
    Ok(Some(dest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Blueprint, Config, Role};

    #[test]
    fn take_moves_the_inbox_into_the_env() {
        let dir = tempfile::tempdir().unwrap();
        let (root, env) = (dir.path(), dir.path().join(".claude-env-me"));
        assert!(take_inbox(root, &env, "me", "202610031200").unwrap().is_none());
        std::fs::write(root.join("me.NOTE.md"), "hi").unwrap();
        let p = take_inbox(root, &env, "me", "202610031200").unwrap().unwrap();
        assert_eq!(p, env.join("inbox").join("20261003-1200.md"));
        assert!(!root.join("me.NOTE.md").exists());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "hi");
        // A second take in the same minute gets its own file.
        std::fs::write(root.join("me.NOTE.md"), "again").unwrap();
        let q = take_inbox(root, &env, "me", "202610031200").unwrap().unwrap();
        assert_eq!(q, env.join("inbox").join("20261003-1200-2.md"));
    }

    fn cfg(names: &[&str]) -> Config {
        Config {
            blueprints: names
                .iter()
                .map(|n| Blueprint {
                    name: n.to_string(),
                    model: "opus".into(),
                    agent: "claude".into(),
                    claude_md: None,
                    role: Role::Maintainer,
                    effort: "high".into(),
                    mirror_root: None,
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn names_resolve_case_insensitively_and_typos_fail() {
        let c = cfg(&["OpsLead", "9webdev", "Site-builderMainDev"]);
        assert_eq!(resolve_names(&c, &["opslead".into()]).unwrap(), ["OpsLead"]);
        let e = resolve_names(&c, &["sitebuildermaindev".into()]).unwrap_err().to_string();
        assert!(e.contains("Did you mean: Site-builderMainDev"), "{e}");
        let e = resolve_names(&c, &["9webbdev".into()]).unwrap_err().to_string();
        assert!(e.contains("Known:"), "{e}");
        let e = resolve_names(&cfg(&[]), &["x".into()]).unwrap_err().to_string();
        assert!(e.ends_with("No blueprints yet."), "{e}");
    }

    #[test]
    fn targets_split_into_local_and_routed() {
        let mut c = cfg(&["dev"]);
        let e = split_targets(&c, &["X@laptop-main".into()]).unwrap_err().to_string();
        assert!(e.contains("no route to machine 'laptop-main'. Add one: aello config machines.laptop-main.note"), "{e}");
        c.machines.insert("laptop-main".into(), config::Machine { note: "ssh vps note-to-laptop laptop-main {env} --from {from}".into() });
        let e = split_targets(&c, &["X@laptop-main".into()]).unwrap_err().to_string();
        assert!(e.contains("aello config machine <name>"), "{e}");
        c.machine = Some("vps".into());
        let (local, remote) = split_targets(&c, &["dev".into(), "dev@VPS".into(), "OpsLead@Laptop-Main".into()]).unwrap();
        assert_eq!(local, ["dev", "dev"]);
        assert_eq!(remote.len(), 1);
        let (env, machine, route) = &remote[0];
        assert_eq!((env.as_str(), machine.as_str()), ("OpsLead", "laptop-main"));
        assert_eq!(route_argv(route, env, "dev@vps"), ["ssh", "vps", "note-to-laptop", "laptop-main", "OpsLead", "--from", "dev@vps"]);
        let e = split_targets(&c, &["X@nowhere".into()]).unwrap_err().to_string();
        assert!(e.contains("Known: laptop-main"), "{e}");
        c.machines.insert("blank".into(), config::Machine { note: " ".into() });
        let e = split_targets(&c, &["X@blank".into()]).unwrap_err().to_string();
        assert!(e.contains("the route to machine 'blank' is empty"), "{e}");
    }

    #[test]
    fn search_finds_env_dirs() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("work/proj/.claude-env-dev")).unwrap();
        let mut found = vec![];
        search(d.path(), ".claude-env-dev", 4, &mut found);
        assert_eq!(found, [d.path().join("work/proj")]);
    }
}
