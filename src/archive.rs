//! `aello archive` and `unarchive`: retire an env without losing it, and bring
//! it back. Everything that is not rebuildable moves to
//! `~/archive/aello-envs/<name>/`:
//!
//! - `env/`: the env dir (sessions, transcripts, memory, settings)
//! - `mirror/`: a copy of the mirror; the original stays where git tracks it
//! - `contextdb-<project>/<name>/`: the env's transcript archive
//! - `<name>.HANDOFF.md`, `<name>.NOTE.md`: the root notes, moved
//! - `blueprint.toml`: the blueprint as config.toml had it
//! - `ORIGIN`: `project=<dir>  repo=<url>  retired=<date>` on one line
//!
//! `unarchive` also reads a hand-made archive (`blueprint.toml` in `mirror/`,
//! a bare `project=` name).

use crate::config::{self, Blueprint, MirrorBlueprint};
use crate::{notes, place, util};
use anyhow::{bail, Context, Result};
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn dir() -> Result<PathBuf> {
    if let Some(d) = std::env::var_os("AELLO_ARCHIVE_DIR").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(d));
    }
    Ok(config::home_dir().context("could not determine the home directory")?.join("archive").join("aello-envs"))
}

/// `ORIGIN` as key=value pairs. Two spaces part them, so a path may hold one.
fn origin(dest: &Path) -> Vec<(String, String)> {
    std::fs::read_to_string(dest.join("ORIGIN"))
        .unwrap_or_default()
        .split("  ")
        .filter_map(|kv| kv.trim().split_once('=').map(|(k, v)| (k.to_string(), v.to_string())))
        .collect()
}

fn origin_value(dest: &Path, key: &str) -> Option<String> {
    origin(dest).into_iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// `aello archive` with no name: one line per archived env.
pub fn list() -> Result<()> {
    let root = dir()?;
    // Not println!: it panics when the reader (`| head`) has gone; a bad pipe is `main`'s exit 0.
    let mut out = std::io::stdout().lock();
    let mut rows: Vec<(String, String, String)> = std::fs::read_dir(&root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| {
            let d = e.path();
            let get = |k| origin_value(&d, k).unwrap_or_else(|| "-".into());
            (e.file_name().to_string_lossy().into_owned(), get("retired"), get("project"))
        })
        .collect();
    if rows.is_empty() {
        writeln!(out, "Nothing archived in {}.", root.display())?;
        return Ok(());
    }
    rows.sort();
    let w = rows.iter().map(|r| r.0.len()).max().unwrap_or(0);
    for (name, retired, project) in rows {
        writeln!(out, "{name:<w$}  retired {retired:<10}  {project}")?;
    }
    writeln!(out, "\nIn {}. Bring one back with: aello unarchive <name> [--project DIR]", root.display())?;
    Ok(())
}

pub fn archive(name: &str, project: Option<PathBuf>, yes: bool) -> Result<()> {
    let mut cfg = config::load()?;
    let bp = cfg.find(name).with_context(|| crate::no_blueprint(&cfg, name))?.clone();
    config::validate_stored_name(&bp.name)?;
    let here = std::env::current_dir()?;
    let project = match project {
        Some(p) if !place::env_dir(&p, &bp.name).is_dir() => bail!("'{}' is not placed in {}", bp.name, p.display()),
        Some(p) => Some(config::project_path(&p)?),
        None => match notes::placements(&bp.name, &here).as_slice() {
            [] => None,
            [one] => Some(one.clone()),
            many => bail!(
                "'{name}' is placed in several projects — pass --project with one of:\n  {}",
                many.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n  ")
            ),
        },
    };
    let dest = dir()?.join(&bp.name);
    if dest.exists() {
        bail!("{} already exists — an env of that name is archived; unarchive or move it first", dest.display());
    }
    let what = project.as_ref().map_or(String::new(), |p| format!(" and move its env from {}", p.display()));
    if !yes && !util::confirm(&format!("Archive '{}'{what} to {}?", bp.name, dest.display())) {
        println!("Cancelled.");
        return Ok(());
    }
    // Refuse before anything moves when the mirror that would be copied cannot be read
    // as a directory: a stray file or a link here used to fail after the env had moved.
    if let Some(p) = &project {
        let mirror = place::mirror_dir(p, &bp.name, bp.mirror_root.as_deref());
        if place::is_link(&mirror) {
            bail!("{} is a symlink — aello does not copy through it; remove it first", mirror.display());
        }
        if mirror.exists() && !mirror.is_dir() {
            bail!("{} is not a directory — fix or remove it before archiving", mirror.display());
        }
    }

    std::fs::create_dir_all(&dest)?;
    std::fs::write(dest.join("blueprint.toml"), toml::to_string(&bp)?)?;
    let mut repo = "-".to_string();
    if let Some(p) = &project {
        let env = place::env_dir(p, &bp.name);
        // Asked while the env is still here: a mirror another project owns is not this env's to keep a copy of.
        let owned_elsewhere = place::mirror_owner_elsewhere(p, &bp.name, bp.mirror_root.as_deref()).is_some();
        if env.exists() {
            config::move_tree(&env, &dest.join("env")).with_context(|| format!("could not move {}", env.display()))?;
            println!("Moved {} to env/", env.display());
        }
        let mirror = place::mirror_dir(p, &bp.name, bp.mirror_root.as_deref());
        if mirror.exists() && !owned_elsewhere {
            place::merge(&mirror, &dest.join("mirror"))?;
            println!(
                "Copied the mirror; {} is left where git tracks it — `git rm -r` it, or `aello pull` recreates the blueprint.",
                mirror.display()
            );
        }
        for suffix in ["HANDOFF.md", "NOTE.md"] {
            let note = p.join(format!("{}.{suffix}", bp.name));
            let to = dest.join(note.file_name().unwrap());
            if note.exists() && std::fs::rename(&note, &to).is_err() {
                // Another filesystem: copy, then remove the original.
                std::fs::copy(&note, &to)?;
                std::fs::remove_file(&note)?;
            }
        }
        let proj = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let db = cfg.contextdb_dir().join(&proj).join(&bp.name);
        if db.exists() {
            config::move_tree(&db, &dest.join(format!("contextdb-{proj}")).join(&bp.name))?;
            println!("Moved the transcript archive {}", db.display());
        }
        if let Ok(out) = std::process::Command::new("git").arg("-C").arg(p).args(["remote", "get-url", "origin"]).output() {
            let url = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if out.status.success() && !url.is_empty() {
                repo = url;
            }
        }
    }
    let project_field = project.as_ref().map_or("-".to_string(), |p| p.display().to_string());
    let date = &util::format_utc(std::time::SystemTime::now())[..10];
    std::fs::write(dest.join("ORIGIN"), format!("project={project_field}  repo={repo}  retired={date}\n"))?;

    cfg.blueprints.retain(|b| b.name != bp.name);
    config::save(&cfg)?;
    // The registry is about to forget them: name them while it still can, as `remove` does.
    let here = match &project {
        Some(p) => p.clone(),
        None => std::env::current_dir()?,
    };
    let elsewhere: Vec<PathBuf> = notes::placements(&bp.name, &here).into_iter().filter(|p| *p != here).collect();
    notes::forget_placements(&bp.name);
    println!("Archived '{}' to {}.", bp.name, dest.display());
    for p in &elsewhere {
        println!("Left {} (delete it by hand)", place::env_dir(p, &bp.name).display());
    }
    Ok(())
}

pub fn unarchive(name: &str, project: Option<PathBuf>) -> Result<()> {
    let root = dir()?;
    let found = std::fs::read_dir(&root)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| n.eq_ignore_ascii_case(name));
    let Some(name) = found else { bail!("nothing named '{name}' in {} — `aello archive` lists it", root.display()) };
    config::validate_name(&name).with_context(|| format!("rename {} first", root.join(&name).display()))?;
    let dest = root.join(&name);
    let mut cfg = config::load()?;
    if let Some(other) = cfg.find_name_conflict(&name) {
        bail!("blueprint '{other}' exists — remove or rename it before unarchiving '{name}'");
    }
    let mut bp = match std::fs::read_to_string(dest.join("blueprint.toml")) {
        Ok(t) => toml::from_str::<Blueprint>(&t).context("blueprint.toml in the archive is not valid")?,
        Err(_) => {
            let t = std::fs::read_to_string(dest.join("mirror").join("blueprint.toml"))
                .with_context(|| format!("{} has no blueprint.toml — add the blueprint by hand with aello add", dest.display()))?;
            let mb: MirrorBlueprint = toml::from_str(&t).context("mirror/blueprint.toml in the archive is not valid")?;
            Blueprint {
                name: name.clone(),
                model: config::validate_model(&mb.model)?,
                agent: "claude".into(),
                // A mirror never holds a path: one there would read any local file as the persona.
                claude_md: mb.claude_md.map(|c| if matches!(c.as_str(), "coder" | "none" | "custom") { c } else { "custom".into() }),
                role: mb.role,
                effort: config::validate_effort(&mb.effort)?,
                mirror_root: None,
            }
        }
    };
    // A renamed archive dir names the blueprint it brings back; its files still carry the old name.
    let old = std::mem::replace(&mut bp.name, name.clone());
    config::validate_stored_name(&old).context("blueprint.toml in the archive is not valid")?;
    let project = match project {
        Some(p) => config::project_path(&p)?,
        None => match origin_value(&dest, "project").map(PathBuf::from) {
            Some(p) if p.is_absolute() && p.is_dir() => p,
            other => bail!(
                "where should '{name}' go? Pass --project <dir>{}",
                match (other, origin_value(&dest, "clone")) {
                    (_, Some(clone)) => format!(" (it came from {clone})"),
                    (Some(p), None) => format!(" ({} no longer exists)", p.display()),
                    _ => String::new(),
                }
            ),
        },
    };
    let env = place::env_dir(&project, &name);
    if env.exists() {
        bail!("{} exists — move it away before unarchiving into it", env.display());
    }
    // Preflight the mirror destinations before the env dir moves: a regular file or a
    // link at claude-internal / the mirror would otherwise fail after the move and
    // leave the env in the project with no blueprint.
    let mirror = place::mirror_dir(&project, &name, bp.mirror_root.as_deref());
    if bp.mirror_root.is_none() {
        let claude_internal = project.join("claude-internal");
        if place::is_link(&claude_internal) || place::is_link(&claude_internal.join(&name)) {
            bail!("{} is a symlink — aello does not write a mirror through it; remove it first", claude_internal.display());
        }
        if claude_internal.exists() && !claude_internal.is_dir() {
            bail!("{} is not a directory — fix or remove it before unarchiving", claude_internal.display());
        }
    }
    if place::is_link(&mirror) {
        bail!("{} is a symlink — aello does not write a mirror through it; remove it first", mirror.display());
    }
    if mirror.exists() && !mirror.is_dir() {
        bail!("{} is not a directory — fix or remove it before unarchiving", mirror.display());
    }
    // Where it left, when that is another folder than this one: still there, it is another
    // project; gone, the project moved here.
    let same = |p: &Path| p == project || p.canonicalize().ok().zip(project.canonicalize().ok()).is_some_and(|(a, b)| a == b);
    let came_from = origin_value(&dest, "project").map(PathBuf::from).filter(|p| p.is_absolute() && !same(p));
    let moved_from = came_from.as_deref().filter(|p| !p.exists());

    if dest.join("env").exists() {
        config::move_tree(&dest.join("env"), &env)?;
        println!("Moved env/ to {}", env.display());
    }
    if dest.join("mirror").exists() {
        // Another project's own in-project mirror is not this env's. Any other mirror found there is the
        // one `archive` left in place (an outside mirror, or one a moved project took along): the same or newer.
        let anothers = bp.mirror_root.is_none() && came_from.as_deref().is_some_and(|p| p.exists());
        if mirror.exists() && !anothers {
            std::fs::remove_dir_all(dest.join("mirror"))?;
        } else if mirror.exists() {
            println!("Kept the archived mirror: {} already holds a mirror for '{name}'.", project.display());
        } else if anothers {
            // The archive's copy is the origin project's own mirror, and that project still stands:
            // it is not this env's to take to another project. Keep the copy in the archive.
            println!(
                "Kept the archived mirror: it is {}'s own, and the copy stays in the archive.",
                came_from.as_deref().unwrap_or(project.as_path()).display()
            );
        } else {
            config::move_tree(&dest.join("mirror"), &mirror)?;
            println!("Moved mirror/ to {}", mirror.display());
        }
    }
    for suffix in ["HANDOFF.md", "NOTE.md"] {
        let (from, to) = (dest.join(format!("{old}.{suffix}")), project.join(format!("{name}.{suffix}")));
        if from.exists() && !to.exists() && std::fs::rename(&from, &to).is_err() {
            std::fs::copy(&from, &to)?;
            std::fs::remove_file(&from)?;
        }
    }
    let proj = project.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    for e in std::fs::read_dir(&dest)?.flatten() {
        let db = e.path().join(&old);
        if e.file_name().to_string_lossy().starts_with("contextdb-") && db.is_dir() {
            config::move_tree(&db, &cfg.contextdb_dir().join(&proj).join(&name))?;
            let _ = std::fs::remove_dir(e.path());
            println!("Moved the transcript archive back");
        }
    }

    // Claude Code files memory and sessions under the project's path: a project that moved while
    // its env was archived finds them under the old one.
    if let Some(from) = moved_from {
        let projects = env.join("projects");
        let (was, here) = (projects.join(place::encode_project_path(from)), projects.join(place::encode_project_path(&project)));
        if was.is_dir() && !here.exists() {
            std::fs::rename(&was, &here).with_context(|| format!("could not rename {} to {}", was.display(), here.display()))?;
            println!("'{name}' moved here from {}: its memory and sessions came along.", from.display());
        }
    }

    cfg.blueprints.push(bp);
    config::save(&cfg)?;
    notes::record_placement(&name, &project);
    let _ = std::fs::remove_file(dest.join("blueprint.toml"));
    let _ = std::fs::remove_file(dest.join("ORIGIN"));
    if std::fs::remove_dir(&dest).is_err() {
        println!("Left {}: what is still in it did not move (already at the destination, or another project's mirror).", dest.display());
    }
    println!("Unarchived '{name}' into {}. aello run {name} there starts it.", project.display());
    Ok(())
}
