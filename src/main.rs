use anyhow::{bail, Context, Result};
use clap::{CommandFactory, Parser, Subcommand};
use std::io::Write;
use std::path::{Path, PathBuf};

mod archive;
mod config;
mod contextdb;
mod docs;
mod launch;
mod notes;
mod place;
mod skills;
mod statusline;
mod tui;
mod update;
mod util;

use config::{Blueprint, Instance, Plan, Role};

/// Isolated Claude Code environments — like venvs, but for AI agents.
#[derive(Parser)]
#[command(name = "aello", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Add a blueprint.
    Add {
        name: String,
        /// opus, sonnet, haiku, fable, default, or a full claude-* id.
        #[arg(long)]
        model: String,
        /// Persona: coder, none, custom (a CLAUDE.md you write in the env), or a path to a CLAUDE.md file.
        #[arg(long, default_value = "none")]
        claude_md: String,
        #[arg(long, value_enum, default_value = "standalone")]
        role: Role,
        /// low, medium, high, xhigh or max.
        #[arg(long, default_value = "high")]
        effort: String,
    },
    /// List blueprints.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Edit a blueprint. Changes reach an env on its next run.
    Edit {
        name: String,
        /// Also moves the env dir, mirror and root notes in every project that holds its env dir, and names the others.
        #[arg(long)]
        rename: Option<String>,
        /// default, opus, sonnet, haiku, fable or a full claude-* id.
        #[arg(long)]
        model: Option<String>,
        /// coder, none, custom or a file path.
        #[arg(long)]
        claude_md: Option<String>,
        #[arg(long, value_enum)]
        role: Option<Role>,
        /// low, medium, high, xhigh or max.
        #[arg(long)]
        effort: Option<String>,
        /// Send the mirror to a private repo's working tree (`-` resets it).
        #[arg(long)]
        mirror_dir: Option<String>,
    },
    /// Remove a blueprint.
    Remove {
        name: String,
        #[arg(long)]
        yes: bool,
        /// Also delete its env dir and mirror in the current project.
        #[arg(long)]
        purge: bool,
    },
    /// Retire a blueprint: its env, notes and transcripts move to ~/archive/aello-envs/<name>/. No name lists the archive.
    Archive {
        name: Option<String>,
        /// The project to take the env from (default: wherever it is placed).
        #[arg(long)]
        project: Option<PathBuf>,
        #[arg(long)]
        yes: bool,
    },
    /// Bring an archived env back: the blueprint, env dir, notes and transcripts.
    Unarchive {
        name: String,
        /// Where to put it (default: the project it was archived from).
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Place a blueprint in the current directory and launch Claude.
    Run {
        /// Optional when there is exactly one blueprint.
        name: Option<String>,
        /// Resume the latest session, or the given session id.
        #[arg(long, num_args = 0..=1, default_missing_value = "")]
        resume: Option<String>,
        /// Run one prompt headless and exit.
        #[arg(short, long)]
        prompt: Option<String>,
        /// Passed to claude after `--`.
        #[arg(last = true)]
        extra: Vec<String>,
    },
    /// First-run setup: login, then a first blueprint.
    Init,
    /// Store the shared Claude login (runs `claude setup-token`).
    Login,
    /// Show or set the plan behind the login.
    Plan {
        #[arg(value_enum)]
        plan: Option<Plan>,
    },
    /// Show config.toml with the token hidden, or get, set or --unset one dotted key (`machine`, `machines.<m>.note`).
    Config {
        key: Option<String>,
        value: Option<String>,
        #[arg(long, requires = "key", conflicts_with = "value")]
        unset: bool,
    },
    /// Leave a note (stdin) in other envs' inboxes, or `--take` this env's. Used by /note and /note-read.
    Note {
        #[arg(required_unless_present = "take")]
        targets: Vec<String>,
        /// Move this env's `<name>.NOTE.md` into `$CLAUDE_CONFIG_DIR/inbox/` and print the new path.
        #[arg(long, conflicts_with = "targets")]
        take: bool,
        /// Sender name (default: the current env).
        #[arg(long)]
        from: Option<String>,
        /// Target project (default: wherever the env is placed).
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Snapshot this env into its tracked mirror. Used by /sync.
    Mirror,
    /// git pull, then create the blueprints this project's mirrors describe and place their envs.
    Pull {
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Adopt the tracked mirror into an existing env (after pulling another machine's work).
    Restore {
        name: String,
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Show a placed env's persona generation, or replace the persona with --from; the blueprint becomes `custom`.
    Persona {
        name: String,
        #[arg(long)]
        from: Option<PathBuf>,
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Search the archived session transcripts in contextdb for a text, newest session first.
    Search { text: String },
    /// Delete archived sessions older than DAYS days from contextdb. Claude Code's own transcripts stay.
    Prune {
        days: u64,
        #[arg(long)]
        yes: bool,
    },
    /// Print bundled docs (no name lists them).
    Docs { name: Option<String> },
    /// Self-update from GitHub releases.
    Update {
        #[arg(long)]
        force: bool,
    },
    /// Print a shell completion script.
    Completions { shell: clap_complete::Shell },
    /// The in-session status line (run by Claude Code).
    #[command(hide = true)]
    Statusline,
}

fn main() {
    update::sweep_old_binaries();
    let result = match Cli::parse().command {
        None => tui::run(),
        Some(cmd) => dispatch(cmd),
    };
    if let Err(e) = result {
        // The reader closed the pipe (`aello list | head`): nothing is wrong.
        if e.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::BrokenPipe) {
            std::process::exit(0);
        }
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

fn dispatch(cmd: Cmd) -> Result<()> {
    match cmd {
        Cmd::Add { name, model, claude_md, role, effort } => add(&name, &model, &claude_md, role, &effort),
        Cmd::List { json } => list(json),
        Cmd::Edit { name, rename, model, claude_md, role, effort, mirror_dir } => {
            edit(&name, rename, model, claude_md, role, effort, mirror_dir)
        }
        Cmd::Remove { name, yes, purge } => remove(&name, yes, purge),
        Cmd::Archive { name: None, .. } => archive::list(),
        Cmd::Archive { name: Some(name), project, yes } => archive::archive(&name, project, yes),
        Cmd::Unarchive { name, project } => archive::unarchive(&name, project),
        Cmd::Run { name, resume, prompt, extra } => {
            // `aello run --resume coder`: clap hands the next word to --resume. A blueprint's name there is the name.
            let (name, resume) = match (name, resume) {
                (None, Some(word)) if !word.is_empty() => match config::load()?.find_name_conflict(&word) {
                    Some(found) => (Some(found.to_string()), Some(String::new())),
                    None => (None, Some(word)),
                },
                other => other,
            };
            let resume = match resume.as_deref() {
                None => launch::Resume::No,
                Some("") => launch::Resume::Latest,
                Some(id) => launch::Resume::Id(id.into()),
            };
            let name = match name {
                Some(n) => n,
                None => match config::load()?.blueprints.as_slice() {
                    [one] => one.name.clone(),
                    [] => bail!("no blueprints — add one with: aello add <name> --model opus"),
                    _ => bail!("several blueprints — say which: aello run <name>"),
                },
            };
            std::process::exit(run(&name, resume, prompt.as_deref(), &extra)?)
        }
        Cmd::Init => init(),
        Cmd::Login => login().map(drop),
        Cmd::Plan { plan: Some(p) } => set_plan(p),
        Cmd::Plan { plan: None } => {
            println!("{}", config::load()?.plan.map_or("not set (aello run will ask)", Plan::as_str));
            Ok(())
        }
        Cmd::Config { key, value, unset } => config_cmd(key.as_deref(), value.as_deref(), unset),
        Cmd::Note { take: true, project, .. } => notes::cmd_take(project),
        Cmd::Note { targets, from, project, .. } => notes::cmd_note(targets, from, project),
        Cmd::Mirror => mirror(),
        Cmd::Pull { project } => pull(project),
        Cmd::Restore { name, project } => restore(&name, project),
        Cmd::Persona { name, from: Some(from), project } => persona(&name, &from, project),
        Cmd::Persona { name, from: None, project } => persona_status(&name, project),
        Cmd::Search { text } => contextdb::search(&config::load()?.contextdb_dir(), &text),
        Cmd::Prune { days, yes } => contextdb::prune(&config::load()?.contextdb_dir(), days, yes),
        Cmd::Docs { name } => docs::cmd(name.as_deref()),
        Cmd::Update { force } => update::run(force).map(|_| ()),
        Cmd::Completions { shell } => {
            clap_complete::generate(shell, &mut Cli::command(), "aello", &mut std::io::stdout());
            Ok(())
        }
        Cmd::Statusline => statusline::run(),
    }
}

/// Look up a blueprint, re-validating its name: config.toml is hand-editable
/// and the name becomes a path component.
fn blueprint(cfg: &config::Config, name: &str) -> Result<Blueprint> {
    let bp = cfg.find(name).with_context(|| no_blueprint(cfg, name))?;
    config::validate_stored_name(&bp.name).with_context(|| format!("invalid blueprint name in config.toml: '{name}'"))?;
    if bp.agent != "claude" {
        bail!("'{name}' is a {} blueprint — only claude is supported now; remove it", bp.agent);
    }
    Ok(bp.clone())
}

/// "no blueprint named …", naming the one it differs from only in case.
fn no_blueprint(cfg: &config::Config, name: &str) -> String {
    let hint = cfg.find_name_conflict(name).map(|n| format!(" — did you mean '{n}'?")).unwrap_or_default();
    format!("no blueprint named '{name}'{hint}")
}

fn here(project: Option<PathBuf>) -> Result<PathBuf> {
    // Absolute: the path is recorded in placements.json and read from other dirs.
    project.map_or_else(|| std::env::current_dir().context("no current directory"), |p| config::project_path(&p))
}

fn add(name: &str, model: &str, claude_md: &str, role: Role, effort: &str) -> Result<()> {
    config::validate_name(name)?;
    let model = config::validate_model(model)?;
    let effort = config::validate_effort(effort)?;
    let claude_md = config::persona_spec(claude_md)?;
    place::resolve_persona(&claude_md)?;
    let mut cfg = config::load()?;
    if let Some(existing) = cfg.find_name_conflict(name) {
        bail!("'{name}' collides with existing blueprint '{existing}' (names are case-insensitive)");
    }
    cfg.blueprints.push(Blueprint {
        name: name.into(),
        model,
        agent: "claude".into(),
        claude_md: Some(claude_md),
        role,
        effort,
        mirror_root: None,
    });
    config::save(&cfg)?;
    println!("Added '{name}' ({}). Launch it in a project with: aello run {name}", role.as_str());
    Ok(())
}

fn list(json: bool) -> Result<()> {
    let cfg = config::load()?;
    let mut out = std::io::stdout().lock();
    if json {
        writeln!(out, "{}", serde_json::to_string_pretty(&cfg.blueprints)?)?;
    } else if cfg.blueprints.is_empty() {
        writeln!(out, "No blueprints. Add one: aello add <name> --model opus --role maintainer")?;
    } else {
        let w = cfg.blueprints.iter().map(|b| b.name.len()).max().unwrap_or(4).max(4);
        let mw = cfg.blueprints.iter().map(|b| b.model.len()).max().unwrap_or(5).max(5);
        writeln!(out, "{:<w$}  {:<mw$}  {:<6}  {:<12}  PERSONA", "NAME", "MODEL", "EFFORT", "ROLE")?;
        for b in &cfg.blueprints {
            writeln!(
                out,
                "{:<w$}  {:<mw$}  {:<6}  {:<12}  {}",
                b.name,
                b.model,
                b.effort,
                b.role.as_str(),
                b.claude_md.as_deref().unwrap_or("none")
            )?;
        }
    }
    Ok(())
}

fn edit(
    name: &str,
    rename: Option<String>,
    model: Option<String>,
    claude_md: Option<String>,
    role: Option<Role>,
    effort: Option<String>,
    mirror_dir: Option<String>,
) -> Result<()> {
    let mut cfg = config::load()?;
    blueprint(&cfg, name)?;
    // `--mirror-dir` may change in the same edit as `--rename`; the old root is
    // where the mirror to move still lives.
    let old_mirror_root = cfg.find(name).and_then(|b| b.mirror_root.clone());
    if let Some(new) = &rename {
        config::validate_name(new)?;
        if new == name {
            bail!("--rename '{new}' is already the blueprint's name");
        }
        if let Some(other) = cfg.find_name_conflict(new) {
            if !other.eq_ignore_ascii_case(name) {
                bail!("'{new}' collides with existing blueprint '{other}'");
            }
        }
    }
    let bp = cfg.blueprints.iter_mut().find(|b| b.name == name).expect("checked");
    let mut changed = false;
    if let Some(m) = model {
        bp.model = config::validate_model(&m)?;
        changed = true;
    }
    if let Some(p) = claude_md {
        let p = config::persona_spec(&p)?;
        place::resolve_persona(&p)?;
        bp.claude_md = Some(p);
        changed = true;
    }
    if let Some(r) = role {
        bp.role = r;
        changed = true;
    }
    if let Some(e) = effort {
        bp.effort = config::validate_effort(&e)?;
        changed = true;
    }
    if let Some(dir) = mirror_dir {
        bp.mirror_root = if dir == "-" {
            None
        } else {
            let p = config::absolute_path(&dir)?;
            if !std::path::Path::new(&p).join(".git").exists() {
                bail!("--mirror-dir '{dir}' must be the working tree of a git repo");
            }
            Some(p)
        };
        changed = true;
    }
    if let Some(new) = &rename {
        bp.name = new.clone();
        changed = true;
    }
    if !changed {
        bail!("nothing to change — pass --rename, --model, --claude-md, --role, --effort or --mirror-dir");
    }
    // Refuse the whole rename before config.toml is touched when a present env cannot be moved:
    // a linked claude-internal, or an old root note/inbox whose new-name file already exists.
    // (Projects that are away or already lack their env are still named by rename_everywhere.)
    if let Some(new) = &rename {
        let cwd = std::env::current_dir()?;
        for project in notes::placements(name, &cwd) {
            let claude_internal = project.join("claude-internal");
            if place::is_link(&claude_internal) || place::is_link(&claude_internal.join(name)) {
                let linked = if place::is_link(&claude_internal) { claude_internal.clone() } else { claude_internal.join(name) };
                bail!(
                    "cannot rename '{name}' to '{new}': {} is a symlink — remove it first",
                    linked.display()
                );
            }
            for suffix in ["HANDOFF.md", "NOTE.md"] {
                let (from, to) = (project.join(format!("{name}.{suffix}")), project.join(format!("{new}.{suffix}")));
                let same_file = from.canonicalize().ok().zip(to.canonicalize().ok()).is_some_and(|(a, b)| a == b);
                if from.exists() && to.exists() && !same_file {
                    bail!(
                        "cannot rename '{name}' to '{new}': {} already exists in {} — move or delete one first",
                        to.file_name().unwrap_or_default().to_string_lossy(),
                        project.display()
                    );
                }
            }
        }
    }
    // rename_everywhere would leave it there, and the next run would adopt it as this env's.
    // With an env on this machine and no mirror under the old name, another desk's rename already
    // moved it: that one is this env's. A blueprint that never ran here has no mirror there either.
    if let (Some(new), Some(root)) = (&rename, &bp.mirror_root) {
        let cwd = std::env::current_dir()?;
        let renamed_elsewhere = !place::mirror_dir(&cwd, name, Some(root)).exists() && !notes::placements(name, &cwd).is_empty();
        if !new.eq_ignore_ascii_case(name) && place::mirror_dir(&cwd, new, Some(root)).exists() && !renamed_elsewhere {
            bail!("a mirror for '{new}' already exists in {root} — move it away first, or pick another name");
        }
    }
    let (new_name, mirror_root) = (bp.name.clone(), bp.mirror_root.clone());
    config::save(&cfg)?;
    if rename.is_some() {
        rename_everywhere(name, &new_name)?;
    }
    if rename.is_some() || old_mirror_root != mirror_root {
        let cwd = std::env::current_dir()?;
        relocate_mirror(name, &new_name, old_mirror_root.as_deref(), mirror_root.as_deref(), &cwd)?;
        update_instance_mirror_roots(&new_name, &cwd, mirror_root.as_deref())?;
    }
    println!("Updated '{new_name}'. Applies on the next `aello run {new_name}`.");
    Ok(())
}

/// Move the env dir, in-project mirror and root notes in every project the
/// registry knows. A project that cannot be moved is named so the user can move
/// it by hand; the config already carries the new name.
fn rename_everywhere(old: &str, new: &str) -> Result<()> {
    let here = std::env::current_dir()?;
    // Asked first: after the loop below, no project holds an env dir under the old name.
    let away = notes::former_placements(old);
    for project in notes::placements(old, &here) {
        match place::rename_placed(&project, old, new) {
            Ok(true) => println!("Moved the env dir (and any in-project mirror) in {} to '{new}'.", project.display()),
            Ok(false) => {}
            Err(e) => eprintln!(
                "warning: {}: {e:#} — move {} to {} by hand",
                project.display(),
                place::env_dir(&project, old).display(),
                place::env_dir(&project, new).display()
            ),
        }
    }
    for away in away {
        eprintln!(
            "note: {} ran '{old}' and holds no env dir now. If it comes back, move its {} to {} by hand before running '{new}' there.",
            away.display(),
            place::env_dir(&away, old).file_name().unwrap_or_default().to_string_lossy(),
            place::env_dir(&away, new).file_name().unwrap_or_default().to_string_lossy()
        );
    }
    notes::rename_placements(old, new);
    Ok(())
}

/// The project that owns the single external mirror: the first placement the
/// registry knows, or the current project when it is the only one.
fn mirror_owner(name: &str, here: &Path) -> Option<PathBuf> {
    notes::first_placement(name).or_else(|| place::env_dir(here, name).is_dir().then(|| here.to_path_buf()))
}

/// Move the mirror when a blueprint is renamed, or its `--mirror-dir` changes.
/// In-project mirrors follow `aello rename_placed`; this covers the external
/// cases, including a move to or from a project's own mirror.
fn relocate_mirror(old_name: &str, new_name: &str, old_root: Option<&str>, new_root: Option<&str>, here: &Path) -> Result<()> {
    if old_root == new_root && old_name == new_name {
        return Ok(());
    }
    let search = if old_name == new_name { old_name } else { new_name };
    let owner = mirror_owner(new_name, here);
    let (src, dst) = match (old_root, new_root) {
        (None, None) => return Ok(()), // rename_placed moved each in-project mirror with its env
        (Some(o), Some(n)) => (place::mirror_dir(here, old_name, Some(o)), place::mirror_dir(here, new_name, Some(n))),
        (Some(o), None) => {
            let Some(owner) = owner else {
                let src = place::mirror_dir(here, old_name, Some(o));
                if src.exists() {
                    eprintln!("note: left the mirror at {} — no project holds '{new_name}' yet", src.display());
                }
                return Ok(());
            };
            (place::mirror_dir(here, old_name, Some(o)), place::mirror_dir(&owner, new_name, None))
        }
        (None, Some(n)) => {
            // rename_placed has already given each in-project mirror its new name.
            let found = notes::placements(new_name, here).into_iter().find(|p| place::mirror_dir(p, search, None).exists());
            let Some(owner) = found.or(owner) else { return Ok(()) };
            (place::mirror_dir(&owner, search, None), place::mirror_dir(here, new_name, Some(n)))
        }
    };
    if src == dst || !src.exists() {
        return Ok(());
    }
    // A link at a project's claude-internal would make this move another tree's dir.
    if old_root.is_none() && src.parent().is_some_and(place::is_link) {
        bail!("{} is a symlink — aello does not move a mirror through it; remove it first", src.parent().unwrap_or(&src).display());
    }
    if new_root.is_none() && dst.parent().is_some_and(place::is_link) {
        bail!("{} is a symlink — aello does not move a mirror through it; remove it first", dst.parent().unwrap_or(&dst).display());
    }
    if dst.exists() {
        // Case-only rename: on Windows and macOS both paths are the same directory.
        let same = src.canonicalize().ok().zip(dst.canonicalize().ok()).is_some_and(|(a, b)| a == b);
        if !same {
            eprintln!("note: left the mirror at {} — {} already exists", src.display(), dst.display());
            return Ok(());
        }
        let tmp = src.with_file_name(format!(".aello-rename-{}", std::process::id()));
        std::fs::rename(&src, &tmp).with_context(|| format!("could not move the mirror {}", src.display()))?;
        if let Err(e) = std::fs::rename(&tmp, &dst) {
            let _ = std::fs::rename(&tmp, &src);
            return Err(e).with_context(|| format!("could not move the mirror to {}", dst.display()));
        }
    } else {
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent).with_context(|| format!("could not create {}", parent.display()))?;
        }
        std::fs::rename(&src, &dst).with_context(|| format!("could not move the mirror {} to {}", src.display(), dst.display()))?;
    }
    println!("Moved the mirror from {} to {}.", src.display(), dst.display());
    Ok(())
}

/// A moved env's `.aello.toml` keeps the root its placement was created with.
fn update_instance_mirror_roots(name: &str, here: &Path, root: Option<&str>) -> Result<()> {
    for project in notes::placements(name, here) {
        let env = place::env_dir(&project, name);
        if let Some(mut inst) = place::load_instance(&env) {
            let want = root.map(str::to_string);
            if inst.mirror_root != want {
                inst.mirror_root = want;
                std::fs::write(env.join(".aello.toml"), toml::to_string_pretty(&inst)?)
                    .with_context(|| format!("could not update {}", env.join(".aello.toml").display()))?;
            }
        }
    }
    Ok(())
}

fn remove(name: &str, yes: bool, purge: bool) -> Result<()> {
    // Not `blueprint()`: a cline blueprint left by 0.2 must be removable.
    let cfg = config::load()?;
    let bp = cfg.find(name).with_context(|| no_blueprint(&cfg, name))?.clone();
    config::validate_stored_name(&bp.name).with_context(|| format!("invalid blueprint name in config.toml: '{name}'"))?;
    let project = std::env::current_dir()?;
    let dirs = [place::env_dir(&project, &bp.name), place::mirror_dir(&project, &bp.name, None)];
    let what = if purge { " and delete its env dir + mirror here" } else { "" };
    if !yes && !util::confirm(&format!("Remove blueprint '{name}'{what}?")) {
        println!("Cancelled.");
        return Ok(());
    }
    // Delete first, then commit the removal to config.toml. A file held open in a
    // live env (the ordinary failure on Windows) used to leave the blueprint gone
    // and the env stranded, with no way to retry the purge.
    for d in dirs.iter().filter(|d| d.exists()) {
        // Behind a linked claude-internal the mirror is another dir's.
        if d.parent().is_some_and(place::is_link) {
            println!("Left {} (claude-internal is a symlink; delete it by hand)", d.display());
        } else if purge {
            std::fs::remove_dir_all(d).with_context(|| format!("could not delete {}", d.display()))?;
            println!("Deleted {}", d.display());
        } else {
            println!("Left {} (--purge deletes it)", d.display());
        }
    }
    let mut cfg = config::load()?;
    cfg.blueprints.retain(|b| b.name != name);
    config::save(&cfg)?;
    // The registry is about to forget them: name them while it still can.
    let elsewhere: Vec<PathBuf> = notes::placements(&bp.name, &project).into_iter().filter(|p| *p != project).collect();
    notes::forget_placements(&bp.name);
    println!("Removed '{name}'.");
    for p in &elsewhere {
        println!("Left {} (delete it by hand)", place::env_dir(p, &bp.name).display());
    }
    if let Some(root) = &bp.mirror_root {
        let m = place::mirror_dir(&project, &bp.name, Some(root));
        if m.exists() {
            println!("Left {} — the --mirror-dir mirror lives in another repo; delete it by hand.", m.display());
        }
    }
    Ok(())
}

/// Place `name` in the current directory and launch it. Returns claude's exit code.
pub fn run(name: &str, resume: launch::Resume, prompt: Option<&str>, extra: &[String]) -> Result<i32> {
    let mut cfg = config::load()?;
    let bp = blueprint(&cfg, name)?;
    let project = std::env::current_dir()?;
    let headless = launch::headless(prompt, extra);
    // Home is no project, and a CLAUDE.md there loads in every env below it.
    let home = config::home_dir().and_then(|h| h.canonicalize().ok());
    if bp.role != Role::Standalone && !place::env_dir(&project, &bp.name).exists() && project.canonicalize().ok() == home && home.is_some() {
        bail!(
            "not placing '{name}' in your home dir: only a standalone blueprint may run there. \
             A {} blueprint scaffolds project files and keeps a mirror — cd into a project and run it there",
            bp.role.as_str()
        );
    }
    // Fail rather than launch a silently persona-less env.
    let persona = place::resolve_persona(bp.claude_md.as_deref().unwrap_or("none"))
        .with_context(|| format!("fix it with: aello edit {name} --claude-md <coder|none|custom|path>"))?;
    let inst = Instance::of(&bp);
    let env = place::place(&project, &inst, persona.as_deref(), bp.role, cfg.machine.as_deref(), &cfg.route_names())?;
    notes::record_placement(&bp.name, &project);

    let token = cfg.oauth_token.clone();
    if token.is_some() {
        place::mark_onboarded(&env)?;
        use std::io::IsTerminal;
        // A headless run's stdout is Claude's: the question waits for an interactive one.
        if cfg.plan.is_none() && !headless && std::io::stdin().is_terminal() {
            cfg.plan = Some(ask_plan()?);
        }
    } else if !env.join(".credentials.json").exists() {
        eprintln!("No shared login (aello login) — Claude will ask '{name}' to log in.");
    }
    // Not on a headless run, whose output is read by a program.
    if !headless {
        if let Some(v) = update::newer() {
            eprintln!("aello {v} is out (this is {}): aello update", env!("CARGO_PKG_VERSION"));
        }
    }
    // Every hook runs under it; without it Claude Code only logs each failure.
    // Windows' Store alias runs, then fails: the exit status counts too. Three hooks need 3.9
    // (str.removeprefix); before 3.6 none parses. The last line counts: a wrapper may print first.
    match std::process::Command::new(place::python()).args(["-c", "import sys; print('%d.%d' % sys.version_info[:2])"]).output() {
        Ok(o) if o.status.success() => {
            let out = String::from_utf8_lossy(&o.stdout);
            let version = out.lines().last().unwrap_or_default().trim();
            let parsed = version.split_once('.').and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)));
            match parsed {
                Some(v) if v < (3, 6) => {
                    eprintln!("warning: {} is Python {version} — aello's hooks (the guard too) need 3.9 and will not run", place::python())
                }
                Some(v) if v < (3, 9) => eprintln!(
                    "warning: {} is Python {version}, older than 3.9 — the session start, the prompt rules and the transcript archive hooks will fail",
                    place::python()
                ),
                _ => {}
            }
        }
        _ => eprintln!("warning: {} is not on PATH — aello's hooks (the guard too) will not run", place::python()),
    }
    if let Err(e) = cfg.migrate_contextdb() {
        eprintln!("warning: could not move ~/aello/contextdb to {}: {e:#}", cfg.contextdb_dir().display());
    }
    launch::launch(&launch::Launch {
        env: &env,
        name: &bp.name,
        effort: &bp.effort,
        token: token.as_deref(),
        plan: cfg.plan,
        contextdb: &cfg.contextdb_dir(),
        resume,
        prompt,
        extra,
    })
}

fn init() -> Result<()> {
    let cfg = config::load()?;
    // Before login: a token is not needed to say that a blueprint is already there,
    // and a cancelled login must not go on to save a blueprint.
    if !cfg.blueprints.is_empty() {
        println!("{} blueprint(s) already exist. Launch one with: aello run <name>", cfg.blueprints.len());
        return Ok(());
    }
    if cfg.oauth_token.is_none() && !login()? {
        return Ok(());
    }
    println!("\nFirst blueprint:");
    let name = ask("Name", "coder", |v| config::validate_name(v).map(|()| v.to_string()))?;
    let model = ask("Model (opus/sonnet/haiku/fable or a claude-* id)", "opus", config::validate_model)?;
    let persona = ask("Persona (coder/none/path)", "coder", |v| place::resolve_persona(&config::persona_spec(v)?).map(|_| v.to_string()))?;
    for r in Role::ALL {
        println!("  {:<12} {}", r.as_str(), r.describe());
    }
    let role = ask("Role", "maintainer", |v| {
        <Role as clap::ValueEnum>::from_str(v, true).map_err(|_| anyhow::anyhow!("pick maintainer, contributor, local or standalone"))
    })?;
    add(&name, &model, &persona, role, "high")
}

/// Prompt until `check` accepts the answer, so a typo costs one line, not the wizard.
fn ask<T>(label: &str, default: &str, check: impl Fn(&str) -> Result<T>) -> Result<T> {
    loop {
        match check(&util::prompt(label, default)?) {
            Ok(v) => return Ok(v),
            Err(e) => println!("  {e}"),
        }
    }
}

/// False when it was cancelled and nothing was saved.
pub fn login() -> Result<bool> {
    let Some(token) = launch::capture_setup_token()? else {
        println!("Cancelled — nothing saved.");
        return Ok(false);
    };
    let mut cfg = config::load()?;
    cfg.oauth_token = Some(token);
    config::save(&cfg)?;
    println!("Saved the shared login. Every env uses it.");
    // The login is saved: a plan question nobody can answer is not a failed login.
    use std::io::IsTerminal;
    match ask_plan() {
        Err(_) if !std::io::stdin().is_terminal() => println!("\nPlan not set. Set it with: aello plan <plan>"),
        other => drop(other?),
    }
    Ok(true)
}

pub fn ask_plan() -> Result<Plan> {
    println!("Which Claude plan is this login on? Claude Code cannot read it from the token.");
    println!("  pro, max, ultra, team, enterprise, or unknown to skip (change later: aello plan <plan>)");
    let plan = loop {
        match <Plan as clap::ValueEnum>::from_str(&util::prompt("Plan", "unknown")?, true) {
            Ok(p) => break p,
            Err(_) => println!("  not a plan"),
        }
    };
    set_plan(plan)?;
    Ok(plan)
}

fn set_plan(plan: Plan) -> Result<()> {
    let mut cfg = config::load()?;
    cfg.plan = Some(plan);
    config::save(&cfg)?;
    println!("Plan: {} (applies on each env's next launch)", plan.as_str());
    Ok(())
}

/// Read or change config.toml without opening it, so the token never reaches a transcript.
fn config_cmd(key: Option<&str>, value: Option<&str>, unset: bool) -> Result<()> {
    let cfg = config::load()?;
    let Some(key) = key else {
        print!("{}", toml::to_string_pretty(&config::shown(&cfg)?)?);
        return Ok(());
    };
    if value.is_none() && !unset {
        let shown = config::shown(&cfg)?;
        match config::lookup(&shown, key).with_context(|| format!("`{key}` is not set"))? {
            toml::Value::String(s) => println!("{s}"),
            v => println!("{v}"),
        }
        return Ok(());
    }
    let cfg = config::set_key(&cfg, key, value)?;
    config::save(&cfg)?;
    match value {
        Some(v) => {
            // What was stored, which for a path is not always what was typed.
            let stored = config::lookup(&config::shown(&cfg)?, key).and_then(|s| s.as_str().map(str::to_string));
            println!("{key} = {} (applies on each env's next launch)", stored.as_deref().unwrap_or(v))
        }
        None => println!("{} removed", key.strip_prefix("machines.").and_then(|k| k.strip_suffix(".note")).map_or(key.to_string(), |m| format!("machines.{m}"))),
    }
    Ok(())
}

/// Run from inside an env (by /sync): snapshot it into its mirror.
fn mirror() -> Result<()> {
    let env = PathBuf::from(std::env::var("CLAUDE_CONFIG_DIR").context("run this from inside an aello env (/sync does)")?);
    let inst = place::load_instance(&env).with_context(|| format!("{} is not an aello env", env.display()))?;
    // An env placed before 0.3.6 has no role in .aello.toml; config.toml is authoritative.
    let inst = match config::load()?.find(&inst.name) {
        Some(bp) => Instance::of(bp),
        None => inst,
    };
    if inst.role == Role::Standalone {
        bail!("'{}' is standalone and keeps no mirror — only maintainer, contributor and local blueprints do", inst.name);
    }
    let project = env.parent().context("env dir has no parent")?;
    if let (Some(root), Some(owner)) = (&inst.mirror_root, place::mirror_owner_elsewhere(project, &inst.name, inst.mirror_root.as_deref())) {
        bail!("{}", place::no_mirror_here(&inst.name, root, &owner));
    }
    // A no-state env takes nothing at adopt; its /sync must not read the absent
    // root note as "stale" and delete another desk's unconsumed handoff.
    let had_state = place::has_mirror_state(&env);
    place::adopt_mirror(project, &env, &inst.name, inst.mirror_root.as_deref(), false)?;
    place::mirror(project, &env, &inst, true, inst.mirror_root.as_deref(), true, had_state)?;
    println!("Mirrored {} to {}", inst.name, place::mirror_dir(project, &inst.name, inst.mirror_root.as_deref()).display());
    Ok(())
}

/// Bring this desk up to date with the repo's envs: pull, create the blueprints
/// the mirrors describe that config.toml lacks, and place every mirrored env
/// (a new one is seeded from its mirror, an existing one adopts it).
pub fn pull(project: Option<PathBuf>) -> Result<()> {
    let project = here(project)?;
    if project.join(".git").exists() {
        let git = || {
            let mut c = std::process::Command::new("git");
            c.arg("-C").arg(&project);
            c
        };
        // A repo git refuses (a broken gitdir, dubious ownership) is not one without an upstream.
        let repo = git().args(["rev-parse", "--git-dir"]).output().context("could not run git")?;
        if !repo.status.success() {
            bail!("git cannot read {}: {}", project.display(), String::from_utf8_lossy(&repo.stderr).trim());
        }
        // A local-role repo, or one without an origin, has nothing to pull from.
        let upstream = git().args(["rev-parse", "--abbrev-ref", "@{u}"]).output().context("could not run git")?.status.success();
        if !upstream {
            println!("Nothing to pull: no upstream for this branch — placing the mirrors as they are.");
        } else if !git().args(["pull", "--ff-only"]).status().context("could not run git")?.success() {
            bail!("git pull failed — fix the tree, then run aello pull again");
        }
    }
    let found = place::mirrored_blueprints(&project)?;
    if found.is_empty() {
        bail!(
            "no mirror with a blueprint.toml under {} — the other desk needs aello 0.3.6 or newer and one /sync",
            project.join("claude-internal").display()
        );
    }
    let mut cfg = config::load()?;
    let mut created = vec![];
    for (name, mb) in &found {
        config::validate_name(name)?;
        if cfg.find(name).is_some() {
            continue;
        }
        if let Some(existing) = cfg.find_name_conflict(name) {
            bail!("mirror '{name}' collides with blueprint '{existing}' (names are case-insensitive)");
        }
        cfg.blueprints.push(Blueprint {
            name: name.clone(),
            model: config::validate_model(&mb.model).with_context(|| format!("claude-internal/{name}/blueprint.toml"))?,
            agent: "claude".into(),
            // As Instance::of maps it: a path from the repo must never be read as this desk's persona.
            claude_md: mb.claude_md.as_deref().map(|c| if matches!(c, "coder" | "none" | "custom") { c } else { "custom" }.to_string()),
            role: mb.role,
            effort: config::validate_effort(&mb.effort).with_context(|| format!("claude-internal/{name}/blueprint.toml"))?,
            mirror_root: None,
        });
        created.push(name.clone());
    }
    if !created.is_empty() {
        config::save(&cfg)?;
    }
    for (name, _) in &found {
        let bp = blueprint(&cfg, name)?;
        let persona = place::resolve_persona(bp.claude_md.as_deref().unwrap_or("none"))?;
        place::place(&project, &Instance::of(&bp), persona.as_deref(), bp.role, cfg.machine.as_deref(), &cfg.route_names())?;
        notes::record_placement(&bp.name, &project);
        let how = if created.contains(name) { "blueprint created" } else { "blueprint known" };
        println!("{name}: {how} ({}, {}, {}); env ready — aello run {name}", bp.model, bp.effort, bp.role.as_str());
    }
    Ok(())
}

fn restore(name: &str, project: Option<PathBuf>) -> Result<()> {
    let mut bp = blueprint(&config::load()?, name)?;
    let project = here(project)?;
    if let Some(cased) = place::mirror_casing(&project, &bp.name, bp.mirror_root.as_deref()) {
        println!("The mirror spells it '{cased}'; renaming '{}' to match.", bp.name);
        edit(&bp.name, Some(cased.clone()), None, None, None, None, None)?;
        bp = blueprint(&config::load()?, &cased)?;
    }
    let env = place::env_dir(&project, &bp.name);
    // A moved project is still the owner it was: the move is followed before the owner is asked.
    if env.is_dir() {
        place::follow_move(&env, &project, &bp.name)?;
    }
    if !env.is_dir() {
        bail!(
            "no env dir at {} — run `aello run {}` in that project first (a fresh clone uses `aello pull`)",
            env.display(),
            bp.name
        );
    }
    if let (Some(root), Some(owner)) = (&bp.mirror_root, place::mirror_owner_elsewhere(&project, &bp.name, bp.mirror_root.as_deref())) {
        bail!("{}", place::no_mirror_here(&bp.name, root, &owner));
    }
    let r = place::restore(&project, &env, &bp.name, bp.mirror_root.as_deref())?;
    println!("Restored '{}': {} memory note(s), {} skill(s), {} command(s).", bp.name, r.memory, r.skills, r.commands);
    if r.handoff {
        println!("Resume note restored; it's delivered on the next launch.");
    }
    if r.persona_differs {
        let snap = place::mirror_dir(&project, &bp.name, bp.mirror_root.as_deref()).join("persona.CLAUDE.md");
        println!("Persona differs from the mirror and was kept. To take the mirror's: aello persona {} --from {}", bp.name, snap.display());
    }
    Ok(())
}

fn persona_status(name: &str, project: Option<PathBuf>) -> Result<()> {
    let bp = blueprint(&config::load()?, name)?;
    let project = here(project)?;
    let env = place::env_dir(&project, &bp.name);
    let mirror = place::mirror_dir(&project, &bp.name, bp.mirror_root.as_deref());
    let (gen, same) = place::persona_status(&env, &mirror)?;
    let vs = match same {
        Some(true) => "same as the mirror".to_string(),
        Some(false) => format!("differs from the mirror's {}", mirror.join("persona.CLAUDE.md").display()),
        None => "no persona in the mirror".to_string(),
    };
    println!("{}: persona {gen}, {}; {vs}", bp.name, env.join("CLAUDE.md").display());
    Ok(())
}

fn persona(name: &str, from: &std::path::Path, project: Option<PathBuf>) -> Result<()> {
    let mut cfg = config::load()?;
    let bp = blueprint(&cfg, name)?;
    let text = std::fs::read_to_string(from).with_context(|| format!("could not read {}", from.display()))?;
    if text.trim().is_empty() {
        bail!("{} is empty — refusing to blank a persona", from.display());
    }
    let env = place::env_dir(&here(project)?, &bp.name);
    let (gen, date) = place::accept_persona(&env, &text)?;
    if let Some(b) = cfg.blueprints.iter_mut().find(|b| b.name == bp.name) {
        b.claude_md = Some("custom".into());
    }
    config::save(&cfg)?;
    println!("{}: persona gen{gen} ({date}) written to {}; blueprint is now `custom`: a project it has not run in yet starts with no persona.", bp.name, env.join("CLAUDE.md").display());
    Ok(())
}
