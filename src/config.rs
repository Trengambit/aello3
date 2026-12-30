//! `config.toml` (blueprints, shared token, plan) and the per-env `.aello.toml`.
//!
//! The on-disk format is the one aello 0.2.x wrote. Keys from dropped features
//! (`cline`, `vault`, `agent`, a blueprint's `caps`/`voice`) are ignored on load
//! and disappear on the next save.

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What a blueprint looks after in a project; decides scaffolding and `/sync`.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
#[clap(rename_all = "lowercase")]
pub enum Role {
    /// Owns CLAUDE.md, CHANGELOG, docs/, README and the GitHub repo, which its first /sync creates.
    Maintainer,
    /// Logs its own change in the CHANGELOG and commits; pushes when the project has an `origin`.
    Contributor,
    /// A maintainer with no remote: commits when there is a `.git`, never pushes.
    Local,
    /// Works alone: no /sync, no mirror, only the .gitignore lines scaffolded.
    #[default]
    Standalone,
}

impl Role {
    pub const ALL: [Role; 4] = [Role::Maintainer, Role::Contributor, Role::Local, Role::Standalone];

    pub fn as_str(self) -> &'static str {
        match self {
            Role::Maintainer => "maintainer",
            Role::Contributor => "contributor",
            Role::Local => "local",
            Role::Standalone => "standalone",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Role::Maintainer => "owns the docs: CLAUDE.md, CHANGELOG, docs/, README + the GitHub repo",
            Role::Contributor => "commits and logs its own change; pushes when there is an origin",
            Role::Local => "owns the docs; commits when there is a .git, never pushes",
            Role::Standalone => "no /sync — works alone",
        }
    }

    /// Has a /sync and a tracked mirror; commits when the project has a `.git`.
    pub fn git(self) -> bool {
        self != Role::Standalone
    }

    /// Works against a remote: /sync pulls and pushes where there is an `origin`; the maintainer creates it.
    pub fn remote(self) -> bool {
        matches!(self, Role::Maintainer | Role::Contributor)
    }

    /// Owns the repo's prose (project CLAUDE.md, README, docs/).
    pub fn owns_docs(self) -> bool {
        matches!(self, Role::Maintainer | Role::Local)
    }
}

/// The Claude plan behind the shared token. Claude Code cannot read it from a
/// `setup-token` credential, so without it every env shows "Claude API".
/// Max 5x and Max 20x became Max and Ultra on 2026-10-30; the old names still
/// parse, and Claude Code still knows the tiers by their old ids.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[clap(rename_all = "kebab-case")]
pub enum Plan {
    Pro,
    #[serde(alias = "max-5x")]
    #[value(alias = "max-5x")]
    Max,
    #[serde(alias = "max-20x")]
    #[value(alias = "max-20x")]
    Ultra,
    Team,
    Enterprise,
    /// Asked and declined: recorded, and no plan is passed to Claude Code.
    Unknown,
}

impl Plan {
    pub fn as_str(self) -> &'static str {
        match self {
            Plan::Pro => "pro",
            Plan::Max => "max",
            Plan::Ultra => "ultra",
            Plan::Team => "team",
            Plan::Enterprise => "enterprise",
            Plan::Unknown => "unknown",
        }
    }

    /// `CLAUDE_CODE_SUBSCRIPTION_TYPE` and `CLAUDE_CODE_RATE_LIMIT_TIER`.
    pub fn claude_env(self) -> Option<(&'static str, Option<&'static str>)> {
        match self {
            Plan::Pro => Some(("pro", None)),
            Plan::Max => Some(("max", Some("default_claude_max_5x"))),
            Plan::Ultra => Some(("max", Some("default_claude_max_20x"))),
            Plan::Team => Some(("team", None)),
            Plan::Enterprise => Some(("enterprise", None)),
            Plan::Unknown => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Blueprint {
    pub name: String,
    pub model: String,
    /// Only `claude` is supported; anything else is refused at run.
    #[serde(default = "claude", skip_serializing_if = "is_claude")]
    pub agent: String,
    /// Persona: `coder`, `none`, `custom`, or a path to a CLAUDE.md file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claude_md: Option<String>,
    #[serde(default)]
    pub role: Role,
    /// Claude Code's `effortLevel`: low, medium, high, xhigh or max.
    #[serde(default = "high")]
    pub effort: String,
    /// Where the `claude-internal/<name>/` mirror goes instead of the project
    /// (a private repo's working tree, for a public project). `~` allowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirror_root: Option<String>,
}

fn claude() -> String {
    "claude".into()
}

fn high() -> String {
    "high".into()
}

pub const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

pub fn validate_effort(effort: &str) -> Result<String> {
    let e = effort.trim().to_lowercase();
    if EFFORTS.contains(&e.as_str()) {
        return Ok(e);
    }
    bail!("unknown effort '{effort}'. Use one of {}", EFFORTS.join(", "))
}

fn is_claude(s: &String) -> bool {
    s == "claude"
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contextdb: Option<String>,
    /// Long-lived token from `claude setup-token`, shared by every env.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<Plan>,
    /// This machine as the other machines' ssh aliases name it; signs cross-machine notes `<env>@<machine>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    #[serde(default)]
    pub blueprints: Vec<Blueprint>,
    /// The other machines a note can reach: `aello note <Env>@<machine>`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub machines: BTreeMap<String, Machine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Machine {
    /// Delivers its stdin as a note there; `{env}` and `{from}` are filled in. Split on whitespace, no shell.
    pub note: String,
}

impl Config {
    pub fn find(&self, name: &str) -> Option<&Blueprint> {
        self.blueprints.iter().find(|b| b.name == name)
    }

    /// Env dir names collide case-insensitively on Windows/macOS.
    pub fn find_name_conflict(&self, name: &str) -> Option<&str> {
        self.blueprints
            .iter()
            .find(|b| b.name.eq_ignore_ascii_case(name))
            .map(|b| b.name.as_str())
    }

    /// The machines a note can be routed to, for the /note skill.
    pub fn route_names(&self) -> Vec<&str> {
        self.machines.keys().map(String::as_str).collect()
    }

    pub fn contextdb_dir(&self) -> PathBuf {
        match &self.contextdb {
            Some(p) => expand_home(p),
            None => directories::BaseDirs::new()
                .map(|b| b.data_dir().join("aello").join("contextdb"))
                .unwrap_or_else(|| expand_home(OLD_CONTEXTDB)),
        }
    }

    /// 0.2 and 0.3.0 defaulted to `~/aello/contextdb`, which sat inside the 0.2
    /// checkout. Move it to the current default unless `contextdb` is set. Runs
    /// on every launch so archives that sessions started before the move write
    /// to the old place are picked up too.
    pub fn migrate_contextdb(&self) -> Result<()> {
        let (old, new) = (expand_home(OLD_CONTEXTDB), self.contextdb_dir());
        if self.contextdb.is_some() || !old.is_dir() || old == new {
            return Ok(());
        }
        move_tree(&old, &new)
    }
}

const OLD_CONTEXTDB: &str = "~/aello/contextdb";

/// Move every file under `from` into the same place under `to`, never
/// overwriting one that exists there, then drop the dirs left empty.
pub fn move_tree(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let dest = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            move_tree(&e.path(), &dest)?;
        } else if !dest.exists() && std::fs::rename(e.path(), &dest).is_err() {
            // Another filesystem: copy, then remove the original.
            std::fs::copy(e.path(), &dest)?;
            std::fs::remove_file(e.path())?;
        }
    }
    let _ = std::fs::remove_dir(from);
    Ok(())
}

/// A blueprint placed into a project: `<env>/.aello.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instance {
    pub name: String,
    pub model: String,
    #[serde(default = "high")]
    pub effort: String,
    #[serde(default)]
    pub role: Role,
    /// `coder`, `none` or `custom`; a path becomes `custom`, since the mirror
    /// carries the persona text and the path is this machine's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claude_md: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirror_root: Option<String>,
}

impl Instance {
    pub fn of(bp: &Blueprint) -> Instance {
        let claude_md = bp.claude_md.as_deref().map(|c| match c {
            "coder" | "none" | "custom" => c.to_string(),
            _ => "custom".to_string(),
        });
        Instance {
            name: bp.name.clone(),
            model: bp.model.clone(),
            effort: bp.effort.clone(),
            role: bp.role,
            claude_md,
            mirror_root: bp.mirror_root.clone(),
        }
    }
}

/// `blueprint.toml` in the mirror: what another desk needs to recreate the
/// blueprint. Written by every mirror, read by `aello pull`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorBlueprint {
    pub model: String,
    #[serde(default = "high")]
    pub effort: String,
    #[serde(default)]
    pub role: Role,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claude_md: Option<String>,
}

pub fn config_dir() -> Result<PathBuf> {
    // Present but empty counts as unset: "" would put config.toml in the cwd.
    if let Some(d) = std::env::var_os("AELLO_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(d));
    }
    let pd = directories::ProjectDirs::from("", "", "aello")
        .context("could not determine config directory")?;
    Ok(pd.config_dir().to_path_buf())
}

pub fn home_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|b| b.home_dir().to_path_buf())
}

pub fn expand_home(p: &str) -> PathBuf {
    if p == "~" {
        return home_dir().unwrap_or_else(|| PathBuf::from(p));
    }
    if let (Some(rest), Some(mut home)) =
        (p.strip_prefix("~/").or_else(|| p.strip_prefix("~\\")), home_dir())
    {
        home.extend(rest.split(['/', '\\']).filter(|c| !c.is_empty()));
        return home;
    }
    PathBuf::from(p)
}

/// `p` with `~` expanded and made absolute, so a stored path means the same file
/// from every project. On Unix its dir is canonical (`absolute` alone keeps `..`,
/// which needs the dir it was typed in) and its last part stays as typed: a persona
/// that is a link keeps following the link. Not on Windows: no `\\?\`.
pub fn absolute_path(p: &str) -> Result<String> {
    let abs = std::path::absolute(expand_home(p)).with_context(|| format!("bad path '{p}'"))?;
    #[cfg(unix)]
    {
        if let (Some(dir), Some(file)) = (abs.parent(), abs.file_name()) {
            if let Ok(real) = dir.canonicalize() {
                return Ok(real.join(file).to_string_lossy().into_owned());
            }
        }
        // No last part to keep: the path ends in `..`.
        if let Ok(real) = abs.canonicalize() {
            return Ok(real.to_string_lossy().into_owned());
        }
    }
    Ok(abs.to_string_lossy().into_owned())
}

/// A `--project` spelled as `current_dir()` spells that dir, so one project is one
/// entry in placements.json (`absolute` alone keeps `..` on Unix). Not canonical
/// on Windows: no `\\?\`.
pub fn project_path(p: &Path) -> Result<PathBuf> {
    #[cfg(unix)]
    if let Ok(real) = p.canonicalize() {
        return Ok(real);
    }
    std::path::absolute(p).with_context(|| format!("bad --project '{}'", p.display()))
}

/// A `claude_md` as stored: the keyword, or the file's absolute path.
pub fn persona_spec(spec: &str) -> Result<String> {
    match spec {
        "coder" | "none" | "custom" => Ok(spec.into()),
        path => absolute_path(path),
    }
}

pub fn load() -> Result<Config> {
    load_path(&config_dir()?.join("config.toml"))
}

/// A missing file is an empty config. Any other read error propagates: callers
/// load → mutate → save, and a default here would overwrite the real file.
fn load_path(path: &Path) -> Result<Config> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            // Not toml's own Display: it quotes the offending line, which may be the token's.
            let mut cfg: Config = toml::from_str(&text).map_err(|e| {
                let line = e.span().map_or(0, |s| text[..s.start].matches('\n').count() + 1);
                anyhow::anyhow!("failed to parse {}: line {line}: {}", path.display(), e.message())
            })?;
            // Pre-persona-choice configs left it blank; `none` is the same thing.
            for bp in &mut cfg.blueprints {
                bp.claude_md.get_or_insert_with(|| "none".into());
            }
            Ok(cfg)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(e).with_context(|| format!("could not read {}", path.display())),
    }
}

/// Atomic, owner-only write: config.toml holds the only copy of the token.
pub fn save(cfg: &Config) -> Result<()> {
    let dir = config_dir()?;
    std::fs::create_dir_all(&dir).context("could not create config dir")?;
    set_mode(&dir, 0o700);
    let path = dir.join("config.toml");
    // One tmp per process: two saves at once must not rename each other's file.
    let tmp = path.with_extension(format!("toml.{}.tmp", std::process::id()));
    std::fs::write(&tmp, toml::to_string_pretty(cfg)?)
        .with_context(|| format!("could not write {}", tmp.display()))?;
    set_mode(&tmp, 0o600);
    std::fs::rename(&tmp, &path)
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
        .with_context(|| format!("could not replace {}", path.display()))?;
    Ok(())
}

/// `aello config`'s view: the config with the token's value hidden, so an agent
/// can read it without the secret landing in its transcript.
pub fn shown(cfg: &Config) -> Result<toml::Table> {
    let mut t = toml::Table::try_from(cfg)?;
    if let Some(v) = t.get_mut("oauth_token") {
        *v = "<hidden>".into();
    }
    Ok(t)
}

/// The value at a dotted key such as `machines.vps.note`.
pub fn lookup<'a>(t: &'a toml::Table, key: &str) -> Option<&'a toml::Value> {
    match key.split_once('.') {
        None => t.get(key),
        Some((first, rest)) => lookup(t.get(first)?.as_table()?, rest),
    }
}

/// Set (`Some`) or remove (`None`) a dotted key. The token changes only through `aello login`.
pub fn set_key(cfg: &Config, key: &str, value: Option<&str>) -> Result<Config> {
    if key == "oauth_token" {
        bail!("the token changes only through `aello login`");
    }
    if key == "blueprints" {
        bail!("blueprints change with `aello edit` and go with `aello remove`");
    }
    let mut root = toml::Table::try_from(cfg)?;
    let (parents, leaf) = key.rsplit_once('.').map_or(("", key), |(p, l)| (p, l));
    let mut t = &mut root;
    for part in parents.split('.').filter(|p| !p.is_empty()) {
        t = t
            .entry(part)
            .or_insert_with(|| toml::Table::new().into())
            .as_table_mut()
            .with_context(|| format!("`{part}` holds no keys to set; blueprints change with `aello edit`"))?;
    }
    match value {
        // Read by every session from its own cwd: a relative path would archive into each project's tree.
        Some(v) if key == "contextdb" => {
            if v.trim().is_empty() {
                bail!("`contextdb` needs a directory; `aello config --unset contextdb` goes back to the default");
            }
            t.insert(leaf.into(), absolute_path(v)?.into());
        }
        Some(v) if v.trim().is_empty() => {
            // A key that does not exist says so first. The probe has to be a value the key's type
            // accepts: `plan` is an enum and would reject the `x` that string keys take.
            let probe = if key == "plan" { "unknown" } else { "x" };
            set_key(cfg, key, Some(probe))?;
            bail!("`{key}` needs a value; `aello config --unset {key}` removes it")
        }
        Some(v) => {
            t.insert(leaf.into(), v.into());
        }
        None if t.remove(leaf).is_none() => bail!("`{key}` is not set"),
        None => {}
    }
    // A machine is its route: with the route unset, the machine goes too.
    if let (None, Some(m)) = (value, key.strip_prefix("machines.").and_then(|k| k.strip_suffix(".note"))) {
        if let Some(machines) = root.get_mut("machines").and_then(|v| v.as_table_mut()) {
            machines.remove(m);
        }
    }
    let new: Config = root.try_into().with_context(|| format!("not a valid `{key}`"))?;
    // Unknown keys deserialize away silently; say so instead of saving nothing.
    if value.is_some() && lookup(&toml::Table::try_from(&new)?, key).is_none() {
        bail!("no config key `{key}`");
    }
    Ok(new)
}

#[cfg(unix)]
fn set_mode(p: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode));
}

#[cfg(not(unix))]
fn set_mode(_: &Path, _: u32) {}

/// A name for a new blueprint: filesystem-safe, and no leading '-', which
/// `aello run -x` would read as a flag.
pub fn validate_name(name: &str) -> Result<()> {
    validate_stored_name(name)?;
    if name.starts_with('-') {
        bail!("name '{name}' cannot start with '-'");
    }
    Ok(())
}

/// Blueprint names become path components, so keep them filesystem-safe. A name
/// already in config.toml may start with '-' (older versions allowed it), so it
/// can still be removed or renamed.
pub fn validate_stored_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("name cannot be empty");
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        bail!("name '{name}' must contain only ASCII letters, digits, '-' or '_'");
    }
    if name.len() > 64 {
        bail!("name is {} characters — keep it to 64 or fewer", name.len());
    }
    let up = name.to_ascii_uppercase();
    let device = matches!(up.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (up.len() == 4
            && (up.starts_with("COM") || up.starts_with("LPT"))
            && matches!(up.as_bytes()[3], b'1'..=b'9'));
    if device {
        bail!("name '{name}' is a reserved device name on Windows — pick another");
    }
    Ok(())
}

/// Accept a known alias or any full `claude-*` id; returns the normalised value.
pub fn validate_model(model: &str) -> Result<String> {
    let m = model.trim().to_lowercase();
    if ["opus", "sonnet", "haiku", "fable", "default"].contains(&m.as_str())
        || m.strip_prefix("claude-").is_some_and(|r| !r.is_empty())
    {
        return Ok(m);
    }
    bail!("unknown model '{model}'. Use opus, sonnet, haiku, fable, default or a full claude-* id")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contextdb_moves_without_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let (old, new) = (dir.path().join("old"), dir.path().join("new"));
        std::fs::create_dir_all(old.join("proj/env")).unwrap();
        std::fs::create_dir_all(new.join("proj/env")).unwrap();
        std::fs::write(old.join("proj/env/a.jsonl"), "a").unwrap();
        std::fs::write(old.join("proj/env/b.jsonl"), "old b").unwrap();
        std::fs::write(new.join("proj/env/b.jsonl"), "new b").unwrap();
        move_tree(&old, &new).unwrap();
        assert_eq!(std::fs::read_to_string(new.join("proj/env/a.jsonl")).unwrap(), "a");
        assert_eq!(std::fs::read_to_string(new.join("proj/env/b.jsonl")).unwrap(), "new b");
        // The clash stays behind rather than being lost; everything else is gone.
        assert!(old.join("proj/env/b.jsonl").exists());
        assert!(!old.join("proj/env/a.jsonl").exists());
    }

    #[test]
    fn machine_round_trips_and_is_optional() {
        let cfg: Config = toml::from_str("machine = \"vps\"\n").unwrap();
        assert_eq!(cfg.machine.as_deref(), Some("vps"));
        assert!(toml::to_string(&cfg).unwrap().contains("machine = \"vps\""));
        assert!(toml::from_str::<Config>("").unwrap().machine.is_none());
    }

    #[test]
    fn machine_routes_round_trip_after_the_blueprints() {
        let text = "machine = \"vps\"\n\n[[blueprints]]\nname = \"dev\"\nmodel = \"opus\"\n\n\
                    [machines.laptop-main]\nnote = \"note-to-laptop laptop-main {env} --from {from}\"\n";
        let cfg: Config = toml::from_str(text).unwrap();
        assert_eq!(cfg.machines["laptop-main"].note, "note-to-laptop laptop-main {env} --from {from}");
        let out = toml::to_string(&cfg).unwrap();
        assert!(out.find("[[blueprints]]").unwrap() < out.find("[machines.laptop-main]").unwrap(), "{out}");
        assert_eq!(toml::from_str::<Config>(&out).unwrap().machines.len(), 1);
    }

    #[test]
    fn loads_a_0_2_config_and_drops_dead_keys() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.toml");
        std::fs::write(
            &p,
            r#"oauth_token = "sk-ant-oat01-placeholder"
plan = "max-5x"
vault = "C:/vault.ps1"

[[blueprints]]
name = "TechnicalDirector"
model = "opus"
agent = "claude"
claude_md = "custom"
role = "maintainer"
mirror_root = "/home/user/aello-internal"

[[blueprints]]
name = "old"
model = "sonnet"
"#,
        )
        .unwrap();
        let cfg = load_path(&p).unwrap();
        assert_eq!(cfg.plan, Some(Plan::Max)); // 0.2 name still parses
        let td = cfg.find("TechnicalDirector").unwrap();
        assert_eq!(td.role, Role::Maintainer);
        assert_eq!(td.mirror_root.as_deref(), Some("/home/user/aello-internal"));
        let old = cfg.find("old").unwrap();
        assert_eq!(old.role, Role::Standalone);
        assert_eq!(old.claude_md.as_deref(), Some("none"));
        let out = toml::to_string_pretty(&cfg).unwrap();
        assert!(!out.contains("vault") && !out.contains("agent"));
    }

    #[test]
    fn missing_file_is_empty_but_other_errors_propagate() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load_path(&dir.path().join("nope.toml")).unwrap().blueprints.is_empty());
        assert!(load_path(dir.path()).is_err());
    }

    #[test]
    fn parse_error_hides_the_token() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("config.toml");
        let secret = ["SECRET", "SECRET"].concat();
        for text in [format!("plan = \"pro\"\noauth_token = sk-ant-dummy-{secret}\n"), format!("oauth_token = \"sk-ant-dummy-{secret}\n")] {
            std::fs::write(&p, text).unwrap();
            let err = format!("{:#}", load_path(&p).unwrap_err());
            assert!(!err.contains(&secret) && err.contains("config.toml"), "{err}");
        }
        let err = format!("{:#}", load_path(&p).unwrap_err());
        assert!(err.contains("line 1"), "{err}");
    }

    #[test]
    fn names_and_models() {
        assert!(validate_name("8hqdev").is_ok());
        assert!(validate_name("../x").is_err());
        assert!(validate_name("com1").is_err());
        assert!(validate_name("-x").is_err() && validate_name("x-").is_ok() && validate_stored_name("-x").is_ok());
        assert_eq!(validate_model(" Opus ").unwrap(), "opus");
        assert!(validate_model("gpt-5").is_err());
        assert_eq!(validate_model("fable").unwrap(), "fable");
        assert_eq!(validate_effort(" High ").unwrap(), "high");
        assert!(validate_effort("turbo").is_err());
    }
}
