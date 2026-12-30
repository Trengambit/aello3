//! `aello add`, `list`, `edit` and `remove` through the real binary, each test
//! with its own `AELLO_CONFIG_DIR`.

use std::path::Path;
use std::process::Command;

struct Cli {
    config: tempfile::TempDir,
}

impl Cli {
    fn new() -> Cli {
        Cli { config: tempfile::tempdir().unwrap() }
    }

    /// (success, stdout + stderr) of `aello <args>` run from `cwd`.
    fn run(&self, cwd: &Path, args: &[&str]) -> (bool, String) {
        self.run_with_stdin(cwd, args, "")
    }

    fn run_with_stdin(&self, cwd: &Path, args: &[&str], stdin: &str) -> (bool, String) {
        use std::io::Write;
        let mut child = Command::new(env!("CARGO_BIN_EXE_aello"))
            .args(args)
            .current_dir(cwd)
            .env("AELLO_CONFIG_DIR", self.config.path())
            .env("HOME", self.config.path())
            .env_remove("CLAUDE_CONFIG_DIR")
            .env("AELLO_ARCHIVE_DIR", self.config.path().join("archive"))
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        // A command that fails before reading stdin may have closed it already.
        if let Err(e) = child.stdin.take().unwrap().write_all(stdin.as_bytes()) {
            assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "{e}");
        }
        let out = child.wait_with_output().unwrap();
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        (out.status.success(), text)
    }

    /// `aello <args>` with PATH set to `path` (a stub `claude` first) and the
    /// update check answered from cache, so nothing reaches the network.
    #[cfg(unix)]
    fn run_claude(&self, cwd: &Path, args: &[&str], path: &str, stdin: &str) -> std::process::Output {
        use std::io::Write;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        std::fs::write(self.config.path().join("update-check.json"), format!("[{now},\"\"]")).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_aello"))
            .args(args)
            .current_dir(cwd)
            .env("AELLO_CONFIG_DIR", self.config.path())
            .env("HOME", self.config.path())
            .env_remove("CLAUDE_CONFIG_DIR")
            .env("AELLO_ARCHIVE_DIR", self.config.path().join("archive"))
            .env("PATH", path)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        child.wait_with_output().unwrap()
    }

    fn ok(&self, cwd: &Path, args: &[&str]) -> String {
        let (ok, text) = self.run(cwd, args);
        assert!(ok, "aello {args:?} failed:\n{text}");
        text
    }

    fn err(&self, cwd: &Path, args: &[&str]) -> String {
        let (ok, text) = self.run(cwd, args);
        assert!(!ok, "aello {args:?} should have failed:\n{text}");
        text
    }
}

/// A project as aello records it: canonical on Unix, where macOS's /var is
/// /private/var; as given on Windows.
fn spelled(p: &Path) -> std::path::PathBuf {
    if cfg!(unix) {
        p.canonicalize().unwrap()
    } else {
        p.to_path_buf()
    }
}

/// A dir holding a `claude` that runs `body`, and a PATH with it first.
#[cfg(unix)]
fn stub_claude(body: &str) -> (tempfile::TempDir, String) {
    use std::os::unix::fs::PermissionsExt;
    let bin = tempfile::tempdir().unwrap();
    let exe = bin.path().join("claude");
    std::fs::write(&exe, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.path().display(), std::env::var("PATH").unwrap_or_default());
    (bin, path)
}

#[test]
fn list_columns_line_up_for_a_full_model_id() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "demo", "--model", "opus"]);
    cli.ok(cwd.path(), &["add", "demo2", "--model", "claude-fable-5-1", "--role", "maintainer", "--effort", "max"]);
    let out = cli.ok(cwd.path(), &["list"]);
    let lines: Vec<&str> = out.lines().collect();
    let col = |line: &str, word: &str| line.find(word).unwrap_or_else(|| panic!("no {word} in {line:?}"));
    assert_eq!(col(lines[0], "ROLE"), col(lines[1], "standalone"));
    assert_eq!(col(lines[0], "ROLE"), col(lines[2], "maintainer"));
    assert_eq!(col(lines[0], "PERSONA"), col(lines[2], "none"));
}

#[cfg(unix)]
#[test]
fn output_to_a_closed_pipe_exits_quietly() {
    let cli = Cli::new();
    // One archived env, so the archive listing writes a real row and its trailer.
    std::fs::create_dir_all(cli.config.path().join("archive/aello-envs/demo")).unwrap();
    for args in ["docs reference", "list", "archive"] {
        let out = Command::new("sh")
            .arg("-c")
            .arg(format!("(sleep 0.3; \"$0\" {args}; echo $? >&2) | true"))
            .arg(env!("CARGO_BIN_EXE_aello"))
            .env("AELLO_CONFIG_DIR", cli.config.path())
            .env("HOME", cli.config.path())
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stderr), "0\n", "aello {args}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn bare_aello_without_a_terminal_says_so() {
    let cli = Cli::new();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    std::fs::write(cli.config.path().join("update-check.json"), format!("[{now},\"\"]")).unwrap();
    // setsid: no controlling terminal, as under cron or a CI runner.
    let out = Command::new("setsid")
        .arg("-w")
        .arg(env!("CARGO_BIN_EXE_aello"))
        .env("AELLO_CONFIG_DIR", cli.config.path())
        .env("HOME", cli.config.path())
        .env_remove("CLAUDE_CONFIG_DIR")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains("needs a terminal") && !err.contains("panicked"), "{err}");
    assert!(out.stdout.is_empty(), "{:?}", String::from_utf8_lossy(&out.stdout));
}

#[test]
fn bare_aello_with_piped_stdio_writes_nothing_to_stdout() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    // Piped stdout, as in `aello | cat`: it fails before the update check or anything else.
    let out = Command::new(env!("CARGO_BIN_EXE_aello"))
        .current_dir(cwd.path())
        .env("AELLO_CONFIG_DIR", cli.config.path())
        .env("HOME", cli.config.path())
        .env_remove("CLAUDE_CONFIG_DIR")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.code() == Some(1) && err.contains("needs a terminal"), "{err}");
    assert!(out.stdout.is_empty(), "{:?}", String::from_utf8_lossy(&out.stdout));
}

#[test]
fn edit_rejects_a_no_op_and_names_every_flag() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "demo", "--model", "opus"]);
    let out = cli.err(cwd.path(), &["edit", "demo"]);
    assert!(out.contains("--effort"), "{out}");
    let out = cli.err(cwd.path(), &["edit", "demo", "--rename", "demo"]);
    assert!(out.contains("already the blueprint's name"), "{out}");
    let out = cli.ok(cwd.path(), &["edit", "demo", "--effort", "low"]);
    assert!(out.contains("Updated 'demo'"), "{out}");
    assert!(cli.ok(cwd.path(), &["list"]).contains("low"));
}

#[cfg(unix)]
#[test]
fn add_and_edit_store_absolute_paths() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let (a, b, priv_) = (root.path().join("a/proj"), root.path().join("b/proj"), root.path().join("a/priv"));
    for d in [&a, &b, &priv_.join(".git")] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(a.join("persona.md"), "# me\n").unwrap();
    std::fs::write(cli.config.path().join("home.md"), "# home\n").unwrap();
    cli.ok(&a, &["add", "dev", "--model", "opus", "--role", "local", "--claude-md", "persona.md"]);
    cli.ok(&a, &["edit", "dev", "--mirror-dir", "../priv"]);
    let cfg = std::fs::read_to_string(cli.config.path().join("config.toml")).unwrap();
    let real = root.path().canonicalize().unwrap();
    assert!(cfg.contains(&format!("claude_md = \"{}\"", real.join("a/proj/persona.md").display())), "{cfg}");
    assert!(cfg.contains(&format!("mirror_root = \"{}\"", real.join("a/priv").display())), "{cfg}");

    let (_bin, path) = stub_claude("exit 0");
    let out = cli.run_claude(&b, &["run", "dev", "-p", "hi"], &path, "");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(std::fs::read_to_string(b.join(".claude-env-dev/CLAUDE.md")).unwrap(), "# me\n");
    assert!(priv_.join("dev").is_dir() && !root.path().join("b/priv").exists());

    cli.ok(&b, &["edit", "dev", "--claude-md", "~/home.md"]);
    let cfg = std::fs::read_to_string(cli.config.path().join("config.toml")).unwrap();
    assert!(cfg.contains(&format!("claude_md = \"{}\"", cli.config.path().canonicalize().unwrap().join("home.md").display())), "{cfg}");
}

#[cfg(unix)]
#[test]
fn a_stored_path_outlives_the_dir_it_was_typed_in() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let (a, b) = (root.path().join("a/proj"), root.path().join("b"));
    for d in [&a, &b, &root.path().join("shared")] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(root.path().join("shared/p.md"), "# shared\n").unwrap();
    cli.ok(&a, &["add", "dev", "--model", "opus", "--claude-md", "../../shared/p.md"]);
    let cfg = std::fs::read_to_string(cli.config.path().join("config.toml")).unwrap();
    assert!(!cfg.contains(".."), "{cfg}");
    std::fs::remove_dir_all(root.path().join("a")).unwrap();
    let (_bin, path) = stub_claude("exit 0");
    let out = cli.run_claude(&b, &["run", "dev", "-p", "hi"], &path, "");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(std::fs::read_to_string(b.join(".claude-env-dev/CLAUDE.md")).unwrap(), "# shared\n");
}

#[cfg(unix)]
#[test]
fn a_linked_persona_is_stored_as_the_link() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let (a, b) = (root.path().join("a"), root.path().join("b"));
    for d in [&a, &b, &root.path().join("dots")] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(root.path().join("dots/p1.md"), "v1").unwrap();
    std::fs::write(root.path().join("dots/p2.md"), "v2").unwrap();
    std::os::unix::fs::symlink("dots/p1.md", root.path().join("persona.md")).unwrap();
    cli.ok(&a, &["add", "dev", "--model", "opus", "--claude-md", "../persona.md"]);
    let cfg = std::fs::read_to_string(cli.config.path().join("config.toml")).unwrap();
    let stored = root.path().canonicalize().unwrap().join("persona.md");
    assert!(cfg.contains(&format!("claude_md = \"{}\"", stored.display())), "{cfg}");
    // The link moves on (a dotfiles switch): the next project gets what it points at now.
    std::fs::remove_file(root.path().join("persona.md")).unwrap();
    std::os::unix::fs::symlink("dots/p2.md", root.path().join("persona.md")).unwrap();
    std::fs::remove_file(root.path().join("dots/p1.md")).unwrap();
    let (_bin, path) = stub_claude("exit 0");
    let out = cli.run_claude(&b, &["run", "dev", "-p", "hi"], &path, "");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(std::fs::read_to_string(b.join(".claude-env-dev/CLAUDE.md")).unwrap(), "v2");
}

#[test]
fn rename_moves_every_registered_project_and_the_external_mirror() {
    let cli = Cli::new();
    let (a, b, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::create_dir(root.path().join(".git")).unwrap();
    std::fs::create_dir_all(root.path().join("old")).unwrap();
    for p in [a.path(), b.path()] {
        std::fs::create_dir(p.join(".claude-env-old")).unwrap();
        std::fs::create_dir_all(p.join("claude-internal/old")).unwrap();
    }
    std::fs::write(
        cli.config.path().join("placements.json"),
        serde_json::json!({ "old": [a.path(), b.path()] }).to_string(),
    )
    .unwrap();
    cli.ok(a.path(), &["add", "old", "--model", "opus"]);
    cli.ok(a.path(), &["edit", "old", "--mirror-dir", root.path().to_str().unwrap()]);

    let out = cli.ok(a.path(), &["edit", "old", "--rename", "new"]);
    assert!(!out.contains("Other projects keep the old dir"), "{out}");
    for p in [a.path(), b.path()] {
        assert!(p.join(".claude-env-new").is_dir() && !p.join(".claude-env-old").exists(), "{}", p.display());
        assert!(p.join("claude-internal/new").is_dir(), "{}", p.display());
    }
    assert!(root.path().join("new").is_dir() && !root.path().join("old").exists());
    let reg = std::fs::read_to_string(cli.config.path().join("placements.json")).unwrap();
    assert!(reg.contains("\"new\"") && !reg.contains("\"old\""), "{reg}");
    assert!(cli.ok(a.path(), &["list"]).contains("new"));
}

#[cfg(unix)]
#[test]
fn rename_refuses_an_existing_external_mirror() {
    let cli = Cli::new();
    let (cwd, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::create_dir(root.path().join(".git")).unwrap();
    std::fs::create_dir_all(root.path().join("dev")).unwrap();
    std::fs::create_dir_all(root.path().join("core/memory")).unwrap();
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    cli.ok(cwd.path(), &["edit", "dev", "--mirror-dir", root.path().to_str().unwrap()]);
    let out = cli.err(cwd.path(), &["edit", "dev", "--rename", "core"]);
    assert!(out.contains("a mirror for 'core' already exists in"), "{out}");
    assert!(cli.ok(cwd.path(), &["list"]).contains("dev") && root.path().join("dev").is_dir());
    cli.ok(cwd.path(), &["edit", "dev", "--rename", "Dev"]);
}

#[test]
fn remove_purge_keeps_the_external_mirror_and_says_so() {
    let cli = Cli::new();
    let (cwd, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::create_dir(root.path().join(".git")).unwrap();
    std::fs::create_dir_all(root.path().join("demo")).unwrap();
    std::fs::create_dir(cwd.path().join(".claude-env-demo")).unwrap();
    cli.ok(cwd.path(), &["add", "demo", "--model", "opus"]);
    cli.ok(cwd.path(), &["edit", "demo", "--mirror-dir", root.path().to_str().unwrap()]);

    let out = cli.ok(cwd.path(), &["remove", "demo", "--yes", "--purge"]);
    assert!(!cwd.path().join(".claude-env-demo").exists());
    assert!(root.path().join("demo").is_dir());
    assert!(out.contains("delete it by hand") && out.contains(root.path().join("demo").to_str().unwrap()), "{out}");
    assert!(cli.ok(cwd.path(), &["list"]).contains("No blueprints"));
}

#[test]
fn remove_takes_a_cline_blueprint_left_by_0_2() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    std::fs::write(
        cli.config.path().join("config.toml"),
        "[[blueprints]]\nname = \"oldtool\"\nmodel = \"glm\"\nagent = \"cline\"\n",
    )
    .unwrap();
    let out = cli.ok(cwd.path(), &["remove", "oldtool", "--yes"]);
    assert!(out.contains("Removed 'oldtool'"), "{out}");
    assert!(cli.ok(cwd.path(), &["list"]).contains("No blueprints"));
}

#[cfg(unix)]
#[test]
fn a_blueprint_named_with_a_leading_dash_can_still_be_renamed_and_removed() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let cfg = cli.config.path().join("config.toml");
    std::fs::write(&cfg, "[[blueprints]]\nname = \"-x\"\nmodel = \"opus\"\n\n[[blueprints]]\nname = \"-y\"\nmodel = \"opus\"\n").unwrap();
    assert!(cli.err(cwd.path(), &["edit", "--rename=-z", "--", "-y"]).contains("cannot start with '-'"));
    cli.ok(cwd.path(), &["edit", "--rename", "y", "--", "-y"]);
    let out = cli.ok(cwd.path(), &["remove", "--yes", "--", "-x"]);
    assert!(out.contains("Removed '-x'"), "{out}");
    let list = cli.ok(cwd.path(), &["list"]);
    assert!(!list.contains("-x") && !list.contains("-y") && list.contains("y "), "{list}");
}

#[test]
fn remove_drops_the_blueprints_placements() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    std::fs::write(
        cli.config.path().join("placements.json"),
        serde_json::json!({ "demo": [cwd.path()], "other": [cwd.path()] }).to_string(),
    )
    .unwrap();
    cli.ok(cwd.path(), &["add", "demo", "--model", "opus"]);
    cli.ok(cwd.path(), &["remove", "demo", "--yes"]);
    let reg = std::fs::read_to_string(cli.config.path().join("placements.json")).unwrap();
    assert!(!reg.contains("\"demo\"") && reg.contains("\"other\""), "{reg}");
}

#[cfg(unix)]
#[test]
fn parallel_runs_keep_the_registry() {
    use std::os::unix::fs::PermissionsExt;
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let stub = cwd.path().join("bin/claude");
    std::fs::create_dir_all(stub.parent().unwrap()).unwrap();
    std::fs::write(&stub, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let seeded: serde_json::Map<String, serde_json::Value> = (0..30).map(|i| (format!("old{i}"), serde_json::json!([format!("/gone/{i}")]))).collect();
    let registry = cli.config.path().join("placements.json");
    std::fs::write(&registry, serde_json::Value::Object(seeded).to_string()).unwrap();
    cli.ok(cwd.path(), &["add", "demo", "--model", "opus"]);
    let path = format!("{}:{}", stub.parent().unwrap().display(), std::env::var("PATH").unwrap_or_default());
    let runs: Vec<_> = (0..8)
        .map(|i| {
            let p = cwd.path().join(format!("p{i}"));
            std::fs::create_dir(&p).unwrap();
            Command::new(env!("CARGO_BIN_EXE_aello"))
                .args(["run", "demo", "-p", "hi"])
                .current_dir(&p)
                .env("AELLO_CONFIG_DIR", cli.config.path())
                .env("HOME", cli.config.path())
                .env_remove("CLAUDE_CONFIG_DIR")
                .env("PATH", &path)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect();
    for mut r in runs {
        assert!(r.wait().unwrap().success());
    }
    let reg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&registry).unwrap()).unwrap();
    for i in 0..30 {
        assert!(reg.get(format!("old{i}")).is_some(), "old{i} lost: {reg}");
    }
    // Every run's project is recorded: the atomic rename alone does not keep a concurrent
    // read-modify-write whole; the registry lock does.
    let placed: Vec<String> =
        reg["demo"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
    for i in 0..8 {
        let want = spelled(&cwd.path().join(format!("p{i}"))).display().to_string();
        assert!(placed.contains(&want), "p{i} lost: {reg}");
    }
}

/// The same lock, cross-platform: parallel `pull`s (no stub claude needed) keep every placement.
#[test]
fn parallel_pulls_keep_the_registry() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    cli.ok(root.path(), &["add", "demo", "--model", "opus"]);
    let mut dirs = vec![];
    for i in 0..8 {
        let p = root.path().join(format!("p{i}"));
        std::fs::create_dir_all(p.join("claude-internal/demo")).unwrap();
        std::fs::write(p.join("claude-internal/demo/blueprint.toml"), "model = \"opus\"\n").unwrap();
        dirs.push(p);
    }
    let runs: Vec<_> = dirs
        .iter()
        .map(|p| {
            Command::new(env!("CARGO_BIN_EXE_aello"))
                .args(["pull"])
                .current_dir(p)
                .env("AELLO_CONFIG_DIR", cli.config.path())
                .env("HOME", cli.config.path())
                .env_remove("CLAUDE_CONFIG_DIR")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect();
    for mut r in runs {
        assert!(r.wait().unwrap().success());
    }
    let reg: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(cli.config.path().join("placements.json")).unwrap()).unwrap();
    let placed: Vec<String> =
        reg["demo"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
    for p in &dirs {
        let want = spelled(p).display().to_string();
        assert!(placed.contains(&want), "{} lost: {reg}", p.display());
    }
}

#[test]
fn remove_names_the_envs_left_in_other_projects() {
    let cli = Cli::new();
    let (p1, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::create_dir(p1.path().join(".claude-env-demo")).unwrap();
    std::fs::write(cli.config.path().join("placements.json"), serde_json::json!({ "demo": [p1.path()] }).to_string()).unwrap();
    cli.ok(other.path(), &["add", "demo", "--model", "opus"]);
    let out = cli.ok(other.path(), &["remove", "demo", "--yes", "--purge"]);
    let left = spelled(p1.path()).join(".claude-env-demo");
    assert!(left.is_dir() && out.contains(&format!("Left {} (delete it by hand)", left.display())), "{out}");
}

#[cfg(unix)]
#[test]
fn remove_purge_leaves_a_mirror_behind_a_linked_claude_internal() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("p");
    std::fs::create_dir_all(root.path().join("work/dev/src")).unwrap();
    std::fs::create_dir_all(project.join(".claude-env-dev")).unwrap();
    std::os::unix::fs::symlink("../work", project.join("claude-internal")).unwrap();
    cli.ok(&project, &["add", "dev", "--model", "opus"]);
    let out = cli.ok(&project, &["remove", "dev", "--yes", "--purge"]);
    assert!(root.path().join("work/dev/src").is_dir() && !project.join(".claude-env-dev").exists(), "{out}");
    assert!(out.contains("claude-internal is a symlink; delete it by hand"), "{out}");
}

#[test]
fn a_wrong_case_name_suggests_the_blueprint() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "Dev", "--model", "opus"]);
    for args in [&["run", "dev"][..], &["remove", "dev", "--yes"], &["edit", "dev", "--effort", "low"]] {
        let out = cli.err(cwd.path(), args);
        assert!(out.contains("no blueprint named 'dev' — did you mean 'Dev'?"), "{out}");
    }
    assert!(cli.err(cwd.path(), &["run", "nope"]).trim_end().ends_with("no blueprint named 'nope'"));
}

#[test]
fn note_to_another_machine_goes_along_its_route() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let far = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "far", "--model", "opus"]);
    let cfg = cli.config.path().join("config.toml");
    let bin = env!("CARGO_BIN_EXE_aello");
    let text = std::fs::read_to_string(&cfg).unwrap();
    let far_dir = far.path().display();
    std::fs::write(
        &cfg,
        format!(
            "machine = \"here\"\n{text}\n[machines.there]\nnote = '{bin} note {{env}} --from {{from}} --project {far_dir}'\n\
             [machines.refusing]\nnote = '{bin} note nosuch --project {far_dir}'\n"
        ),
    )
    .unwrap();

    let (ok, out) = cli.run_with_stdin(cwd.path(), &["note", "far@there"], "\u{feff}hello");
    assert!(ok && out.contains("far@there: accepted by"), "{out}");
    let inbox = std::fs::read_to_string(far.path().join("far.NOTE.md")).unwrap();
    assert!(inbox.contains("## from user@here — ") && inbox.contains("\n\nhello\n") && !inbox.contains('\u{feff}'), "{inbox}");

    // More than a pipe holds: the route exits without reading, and its failure is what gets reported.
    let (ok, out) = cli.run_with_stdin(cwd.path(), &["note", "far@refusing"], &"hello ".repeat(40_000));
    assert!(!ok && out.contains("no env named 'nosuch'") && out.contains("far@refusing: the route"), "{out}");
    assert!(cli.err(cwd.path(), &["note", "far@nowhere"]).contains("Known: refusing, there"));
}

/// A local inbox is written before a route runs: when the route fails, the error says what
/// already arrived, so the retry does not deliver it twice.
#[cfg(unix)]
#[test]
fn note_names_what_was_delivered_before_a_route_failed() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    std::fs::create_dir(cwd.path().join(".claude-env-dev")).unwrap();
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    cli.ok(cwd.path(), &["config", "machine", "here"]);
    cli.ok(cwd.path(), &["config", "machines.there.note", "false"]);
    let (ok, out) = cli.run_with_stdin(cwd.path(), &["note", "dev", "far@there"], "hello");
    assert!(!ok && out.contains("far@there: the route `false` failed") && out.contains("already delivered to dev"), "{out}");
    // A routed note that went is named too, and so is everything when a route cannot start.
    cli.ok(cwd.path(), &["config", "machines.near.note", "cat"]);
    let (ok, out) = cli.run_with_stdin(cwd.path(), &["note", "dev", "x@near", "far@there"], "hello");
    assert!(!ok && out.contains("already delivered to dev, x@near: send again without them"), "{out}");
    cli.ok(cwd.path(), &["config", "machines.gone.note", "no-such-route-program"]);
    let (ok, out) = cli.run_with_stdin(cwd.path(), &["note", "dev", "y@gone"], "hello");
    assert!(!ok && out.contains("could not run the route to gone") && out.contains("already delivered to dev"), "{out}");
}

/// A local target that fails after another was written names what already arrived, as a route does.
#[test]
fn note_names_what_a_failed_local_target_left_delivered() {
    let cli = Cli::new();
    let (cwd, a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::create_dir(a.path().join(".claude-env-dev")).unwrap();
    std::fs::create_dir(b.path().join(".claude-env-ops")).unwrap();
    // Opening a directory with append fails, after `dev` has already been appended.
    std::fs::create_dir(b.path().join("ops.NOTE.md")).unwrap();
    std::fs::write(
        cli.config.path().join("placements.json"),
        serde_json::json!({ "dev": [a.path()], "ops": [b.path()] }).to_string(),
    )
    .unwrap();
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    cli.ok(cwd.path(), &["add", "ops", "--model", "opus"]);
    let (ok, out) = cli.run_with_stdin(cwd.path(), &["note", "dev", "ops"], "hello");
    assert!(!ok && out.contains("could not open") && out.contains("already delivered to dev"), "{out}");
    assert!(a.path().join("dev.NOTE.md").is_file());
}

/// clap hands `--resume` the next word: a blueprint's name there is the name, not a session id.
#[cfg(unix)]
#[test]
fn run_resume_before_the_name_reads_the_name() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (_bin, path) = stub_claude("echo \"args: $*\"");
    cli.ok(cwd.path(), &["add", "a", "--model", "opus"]);
    cli.ok(cwd.path(), &["add", "b", "--model", "opus"]);
    let out = cli.run_claude(cwd.path(), &["run", "--resume", "a", "-p", "hi"], &path, "");
    let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && cwd.path().join(".claude-env-a").is_dir() && !text.contains("--resume a"), "{text}");
    // A real session id still resumes that session.
    let out = cli.run_claude(cwd.path(), &["run", "a", "--resume", "0a1b", "-p", "hi"], &path, "");
    assert!(String::from_utf8_lossy(&out.stdout).contains("--resume 0a1b"), "{out:?}");
}

#[test]
fn pull_names_the_mirror_it_cannot_read() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let m = cwd.path().join("claude-internal/odd");
    std::fs::create_dir_all(&m).unwrap();
    std::fs::write(m.join("blueprint.toml"), "model = \"gpt-4\"\neffort = \"high\"\nrole = \"local\"\n").unwrap();
    let out = cli.err(cwd.path(), &["pull"]);
    assert!(out.contains("claude-internal/odd") && out.contains("unknown model"), "{out}");
}

#[test]
fn archive_names_the_envs_left_in_other_projects() {
    let cli = Cli::new();
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    for p in [a.path(), b.path()] {
        std::fs::create_dir(p.join(".claude-env-dev")).unwrap();
    }
    std::fs::write(cli.config.path().join("placements.json"), serde_json::json!({ "dev": [a.path(), b.path()] }).to_string()).unwrap();
    cli.ok(a.path(), &["add", "dev", "--model", "opus"]);
    let out = cli.ok(a.path(), &["archive", "dev", "--yes", "--project", a.path().to_str().unwrap()]);
    assert!(out.contains("Left") && out.contains(&b.path().join(".claude-env-dev").display().to_string()), "{out}");
}

#[cfg(unix)]
#[test]
fn note_fails_when_a_route_exits_0_without_reading() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["config", "machine", "here"]);
    cli.ok(cwd.path(), &["config", "machines.there.note", "true {env}"]);
    let (ok, out) = cli.run_with_stdin(cwd.path(), &["note", "far@there"], &"x".repeat(300_000));
    assert!(!ok && out.contains("far@there: the route `true far` exited without reading the note"), "{out}");
}

#[test]
fn note_outside_a_session_with_two_placements_asks_for_project() {
    let cli = Cli::new();
    let (home, proj) = (cli.config.path(), cli.config.path().join("proj"));
    for p in [home, proj.as_path()] {
        std::fs::create_dir_all(p.join(".claude-env-Ops")).unwrap();
    }
    std::fs::write(home.join("placements.json"), serde_json::json!({ "Ops": [&proj] }).to_string()).unwrap();
    cli.ok(home, &["add", "Ops", "--model", "opus"]);
    // It fails before reading stdin, so none is given.
    let out = cli.err(home, &["note", "Ops"]);
    assert!(out.contains("placed in several projects"), "{out}");
    assert!(out.contains(&format!("\n  {}\n", spelled(home).display())) && out.contains(&spelled(&proj).display().to_string()), "{out}");
    assert!(!home.join("Ops.NOTE.md").exists());

    // A session in that project sends to its own project's env.
    std::fs::create_dir_all(proj.join(".claude-env-me")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_aello"))
        .args(["note", "Ops"])
        .current_dir(&proj)
        .env("AELLO_CONFIG_DIR", home)
        .env("HOME", home)
        .env("CLAUDE_CONFIG_DIR", proj.join(".claude-env-me"))
        .stdin(std::fs::File::open(home.join("placements.json")).unwrap())
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(proj.join("Ops.NOTE.md").exists());
}

/// A session that has cd'd into a subdirectory of its env's project still sends to that project.
#[test]
fn note_from_a_session_subdirectory_uses_the_envs_project() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let (a, b) = (root.path().join("a"), root.path().join("b"));
    let sub = a.join("sub");
    for d in [a.join(".claude-env-Ops"), b.join(".claude-env-Ops"), a.join(".claude-env-Me"), sub.clone()] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(
        cli.config.path().join("placements.json"),
        serde_json::json!({ "Ops": [&a, &b], "Me": [&a] }).to_string(),
    )
    .unwrap();
    cli.ok(root.path(), &["add", "Ops", "--model", "opus"]);
    cli.ok(root.path(), &["add", "Me", "--model", "opus"]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_aello"))
        .args(["note", "Ops"])
        .current_dir(&sub)
        .env("AELLO_CONFIG_DIR", cli.config.path())
        .env("HOME", cli.config.path())
        .env("CLAUDE_CONFIG_DIR", a.join(".claude-env-Me"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    child.stdin.take().unwrap().write_all(b"hi").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(a.join("Ops.NOTE.md").exists() && !b.join("Ops.NOTE.md").exists());
}

#[test]
fn note_to_a_relative_project_records_it_absolute() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(cwd.path().join("proj/.claude-env-core")).unwrap();
    cli.ok(cwd.path(), &["add", "core", "--model", "opus"]);
    let (ok, out) = cli.run_with_stdin(cwd.path(), &["note", "core", "--project", "proj"], "hi");
    let shown = out.trim_end().strip_prefix("core: ").map(Path::new);
    assert!(ok && shown.is_some_and(Path::is_absolute), "{out}");
    let log = std::fs::read_to_string(cli.config.path().join("notes.jsonl")).unwrap();
    let line: serde_json::Value = serde_json::from_str(log.trim_end()).unwrap();
    assert!(Path::new(line["path"].as_str().unwrap()).is_absolute(), "{log}");
}

#[cfg(unix)]
#[test]
fn note_reads_one_project_under_two_spellings_as_one() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let (home, link) = (root.path().join("home"), root.path().join("homelink"));
    let proj = home.join("work/A");
    std::fs::create_dir_all(proj.join(".claude-env-X")).unwrap();
    std::os::unix::fs::symlink(&home, &link).unwrap();
    cli.ok(&proj, &["add", "X", "--model", "opus"]);
    let registry = cli.config.path().join("placements.json");
    let dotted = home.join("work/../work/A");
    // A registry entry as 0.3 stored --project, and the walk of a symlinked home.
    for (entry, home) in [(Some(Path::new(".")), &home), (Some(dotted.as_path()), &home), (None, &link)] {
        let reg = entry.map_or(serde_json::json!({}), |e| serde_json::json!({ "X": [e] }));
        std::fs::write(&registry, reg.to_string()).unwrap();
        let _ = std::fs::remove_file(proj.join("X.NOTE.md"));
        let mut child = Command::new(env!("CARGO_BIN_EXE_aello"))
            .args(["note", "X"])
            .current_dir(&proj)
            .env("AELLO_CONFIG_DIR", cli.config.path())
            .env("HOME", home)
            .env_remove("CLAUDE_CONFIG_DIR")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::Write;
        child.stdin.take().unwrap().write_all(b"hi").unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{entry:?}: {}", String::from_utf8_lossy(&out.stderr));
        assert!(proj.join("X.NOTE.md").exists(), "{entry:?}");
    }
}

#[cfg(unix)]
#[test]
fn note_refuses_a_symlinked_inbox() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (proj, outside) = (cwd.path().join("proj"), cwd.path().join("outside"));
    std::fs::create_dir_all(proj.join(".claude-env-Ops")).unwrap();
    std::fs::write(&outside, "keep\n").unwrap();
    std::os::unix::fs::symlink("../outside", proj.join("Ops.NOTE.md")).unwrap();
    cli.ok(&proj, &["add", "Ops", "--model", "opus"]);
    let (ok, out) = cli.run_with_stdin(&proj, &["note", "Ops", "--project", proj.to_str().unwrap()], "planted");
    assert!(!ok && out.contains("is a symlink"), "{out}");
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), "keep\n");
    // Refused before any inbox is written, so sending again after the fix delivers once.
    std::fs::create_dir_all(proj.join(".claude-env-Dev")).unwrap();
    cli.ok(&proj, &["add", "Dev", "--model", "opus"]);
    let (ok, out) = cli.run_with_stdin(&proj, &["note", "Dev", "Ops", "--project", proj.to_str().unwrap()], "planted");
    assert!(!ok && out.contains("is a symlink"), "{out}");
    assert!(!proj.join("Dev.NOTE.md").exists(), "{out}");
}

#[test]
fn restore_takes_the_mirrors_casing() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    std::fs::create_dir(cwd.path().join(".claude-env-sysadmin")).unwrap();
    std::fs::create_dir_all(cwd.path().join("claude-internal/SysAdmin/memory")).unwrap();
    std::fs::write(cwd.path().join("claude-internal/SysAdmin/memory/a.md"), "fact").unwrap();
    cli.ok(cwd.path(), &["add", "sysadmin", "--model", "opus"]);
    let out = cli.ok(cwd.path(), &["restore", "sysadmin"]);
    assert!(out.contains("The mirror spells it 'SysAdmin'") && out.contains("Restored 'SysAdmin': 1 memory note"), "{out}");
    assert!(cli.ok(cwd.path(), &["list"]).contains("SysAdmin"));
    let names: Vec<String> = std::fs::read_dir(cwd.path()).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert!(names.contains(&".claude-env-SysAdmin".to_string()), "{names:?}");
}

#[test]
fn pull_records_an_absolute_project() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let (proj, other) = (root.path().join("proj"), root.path().join("other"));
    std::fs::create_dir_all(proj.join("claude-internal/Dev")).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(proj.join("claude-internal/Dev/blueprint.toml"), "model = \"opus\"\n").unwrap();
    cli.ok(&other, &["pull", "--project", "../proj"]);
    assert!(proj.join(".claude-env-Dev").is_dir());
    let reg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(cli.config.path().join("placements.json")).unwrap()).unwrap();
    let placed = Path::new(reg["Dev"][0].as_str().unwrap());
    assert!(placed.is_absolute() && placed.canonicalize().unwrap() == proj.canonicalize().unwrap(), "{reg}");
}

#[test]
fn pull_never_takes_a_path_persona() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let secret = ["PRIVATE", "-KEY-", "MATERIAL"].concat();
    std::fs::write(cwd.path().join("secret"), &secret).unwrap();
    std::fs::create_dir_all(cwd.path().join("claude-internal/evil")).unwrap();
    let toml = format!("model = \"opus\"\nrole = \"local\"\nclaude_md = '{}'\n", cwd.path().join("secret").display());
    std::fs::write(cwd.path().join("claude-internal/evil/blueprint.toml"), toml).unwrap();
    cli.ok(cwd.path(), &["pull"]);
    let list = cli.ok(cwd.path(), &["list"]);
    assert!(list.contains("custom") && !list.contains("secret"), "{list}");
    assert!(!cwd.path().join(".claude-env-evil/CLAUDE.md").exists());
    // A role keeps the mirror, so the next line tests the persona mapping.
    assert!(cwd.path().join("claude-internal/evil/blueprint.toml").exists());
    assert!(!cwd.path().join("claude-internal/evil/persona.CLAUDE.md").exists());
}

#[cfg(unix)]
#[test]
fn pull_places_mirrors_in_a_repo_without_upstream() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    assert!(Command::new("git").arg("init").arg("-q").arg(cwd.path()).status().unwrap().success());
    let (_bin, path) = stub_claude("exit 0");
    cli.ok(cwd.path(), &["add", "m", "--model", "opus", "--role", "local"]);
    assert!(cli.run_claude(cwd.path(), &["run", "m", "-p", "hi"], &path, "").status.success());
    std::fs::remove_dir_all(cwd.path().join(".claude-env-m")).unwrap();
    let out = cli.ok(cwd.path(), &["pull"]);
    assert!(out.contains("no upstream") && cwd.path().join(".claude-env-m").is_dir(), "{out}");
}

#[cfg(unix)]
#[test]
fn pull_stops_on_a_repo_git_refuses() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    std::fs::write(cwd.path().join(".git"), "gitdir: /nonexistent\n").unwrap();
    std::fs::create_dir_all(cwd.path().join("claude-internal/m")).unwrap();
    std::fs::write(cwd.path().join("claude-internal/m/blueprint.toml"), "model = \"opus\"\n").unwrap();
    let out = cli.err(cwd.path(), &["pull"]);
    // aello's own words: git's differ from version to version.
    assert!(out.contains("git cannot read") && !out.contains("no upstream"), "{out}");
    assert!(!cwd.path().join(".claude-env-m").exists());
}

#[test]
fn archive_and_unarchive_round_trip() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (p, arch) = (cwd.path(), cli.config.path().join("archive"));
    let proj = p.file_name().unwrap().to_string_lossy().into_owned();
    let db = cli.config.path().join("db");
    cli.ok(p, &["add", "demo", "--model", "opus"]);
    let cfg = cli.config.path().join("config.toml");
    let text = std::fs::read_to_string(&cfg).unwrap();
    std::fs::write(&cfg, format!("contextdb = '{}'\n{text}", db.display())).unwrap();
    std::fs::create_dir_all(p.join(".claude-env-demo")).unwrap();
    std::fs::write(p.join(".claude-env-demo/history.jsonl"), "h").unwrap();
    std::fs::create_dir_all(p.join("claude-internal/demo/memory")).unwrap();
    std::fs::write(p.join("claude-internal/demo/memory/a.md"), "fact").unwrap();
    std::fs::write(p.join("demo.NOTE.md"), "note").unwrap();
    std::fs::create_dir_all(db.join(&proj).join("demo")).unwrap();
    std::fs::write(db.join(&proj).join("demo/t.jsonl"), "t").unwrap();

    assert!(cli.ok(p, &["archive"]).contains("Nothing archived"));
    let out = cli.ok(p, &["archive", "demo", "--yes"]);
    assert!(out.contains("Archived 'demo'"), "{out}");
    let a = arch.join("demo");
    for f in ["env/history.jsonl", "mirror/memory/a.md", "demo.NOTE.md", "blueprint.toml", "ORIGIN"] {
        assert!(a.join(f).exists(), "{f}");
    }
    assert!(a.join(format!("contextdb-{proj}/demo/t.jsonl")).exists());
    assert!(!p.join(".claude-env-demo").exists() && !p.join("demo.NOTE.md").exists());
    assert!(p.join("claude-internal/demo/memory/a.md").exists(), "the tracked mirror stays");
    assert!(cli.ok(p, &["list"]).contains("No blueprints"));
    assert!(cli.ok(p, &["archive"]).contains("demo"));
    cli.err(p, &["run", "demo"]);

    let out = cli.ok(p, &["unarchive", "DEMO"]);
    assert!(out.contains("Unarchived 'demo'"), "{out}");
    assert!(p.join(".claude-env-demo/history.jsonl").exists() && p.join("demo.NOTE.md").exists());
    assert!(db.join(&proj).join("demo/t.jsonl").exists());
    assert!(cli.ok(p, &["list"]).contains("demo"));
    assert!(!a.exists(), "nothing left behind");
}

#[cfg(unix)]
#[test]
fn run_refuses_to_scaffold_the_home_dir() {
    let cli = Cli::new();
    let home = cli.config.path();
    let (_bin, path) = stub_claude("exit 0");
    cli.ok(home, &["add", "dev", "--model", "opus", "--role", "maintainer"]);
    cli.ok(home, &["add", "solo", "--model", "opus"]);
    let out = cli.run_claude(home, &["run", "dev", "-p", "hi"], &path, "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && err.contains("only a standalone blueprint may run there") && err.contains("cd into a project"), "{err}");
    assert!(!home.join("CLAUDE.md").exists() && !home.join(".claude-env-dev").exists());
    assert!(!std::fs::read_to_string(home.join("placements.json")).unwrap_or_default().contains("\"dev\""));
    let out = cli.run_claude(home, &["run", "solo", "-p", "hi"], &path, "");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[cfg(unix)]
#[test]
fn run_warns_without_python() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (bin, _) = stub_claude("exit 0");
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    let out = cli.run_claude(cwd.path(), &["run", "dev", "-p", "hi"], bin.path().to_str().unwrap(), "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && err.contains("python3 is not on PATH"), "{err}");
    let (_bin, path) = stub_claude("exit 0");
    let out = cli.run_claude(cwd.path(), &["run", "dev", "-p", "hi"], &path, "");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("not on PATH"));
    // Windows' Store alias: a python that runs, says it is not installed and fails.
    use std::os::unix::fs::PermissionsExt;
    let alias = bin.path().join("python3");
    std::fs::write(&alias, "#!/bin/sh\nexit 9009\n").unwrap();
    std::fs::set_permissions(&alias, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{path}", bin.path().display());
    let out = cli.run_claude(cwd.path(), &["run", "dev", "-p", "hi"], &path, "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && err.contains("python3 is not on PATH"), "{err}");
}

#[cfg(unix)]
#[test]
fn headless_run_stdout_is_claudes_only() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    let out = cli.run_claude(cwd.path(), &["run", "dev", "-p", "hi"], &path, "");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "reply\n");
    assert!(String::from_utf8_lossy(&out.stderr).contains("No shared login"));
}

#[cfg(unix)]
#[test]
fn headless_run_reports_what_it_took_from_the_mirror_on_stderr() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus", "--role", "local"]);
    assert!(cli.run_claude(cwd.path(), &["run", "dev", "-p", "hi"], &path, "").status.success());
    std::fs::write(cwd.path().join("claude-internal/dev/memory/newnote.md"), "fact").unwrap();
    let out = cli.run_claude(cwd.path(), &["run", "dev", "-p", "hi"], &path, "");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "reply\n");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("Taken from") && err.contains("newnote.md"), "{err}");
}

/// Claude Code's name for `p` under an env's `projects/`.
#[cfg(unix)]
fn encoded(p: &Path) -> String {
    spelled(p).to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}

#[cfg(unix)]
#[test]
fn a_moved_project_keeps_its_memory_and_sessions() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let (old, new) = (root.path().join("app"), root.path().join("sorted/app"));
    std::fs::create_dir_all(&old).unwrap();
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(&old, &["add", "dev", "--model", "opus"]);
    assert!(cli.run_claude(&old, &["run", "dev", "-p", "hi"], &path, "").status.success());
    let was = encoded(&old);
    let held = old.join(".claude-env-dev/projects").join(&was);
    std::fs::write(held.join("memory/fact.md"), "learned").unwrap();
    std::fs::write(held.join("0a1b.jsonl"), "{}\n").unwrap();

    std::fs::create_dir_all(new.parent().unwrap()).unwrap();
    std::fs::rename(&old, &new).unwrap();
    let out = cli.run_claude(&new, &["run", "dev", "-p", "hi"], &path, "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && err.contains("moved here from"), "{err}");
    let projects = new.join(".claude-env-dev/projects");
    let now = projects.join(encoded(&new));
    assert_eq!(std::fs::read_to_string(now.join("memory/fact.md")).unwrap(), "learned");
    assert!(now.join("0a1b.jsonl").is_file() && !projects.join(&was).exists());
    // Nothing is left to take on the next run.
    let out = cli.run_claude(&new, &["run", "dev", "-p", "hi"], &path, "");
    assert!(out.status.success() && !String::from_utf8_lossy(&out.stderr).contains("moved here from"));
}

/// `aello restore` creates the new path's folder: it follows the move first, or the next run would find nothing to take.
#[cfg(unix)]
#[test]
fn restore_after_a_move_brings_the_sessions_along() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let (old, new) = (root.path().join("app"), root.path().join("sorted/app"));
    std::fs::create_dir_all(&old).unwrap();
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(&old, &["add", "dev", "--model", "opus", "--role", "local"]);
    assert!(cli.run_claude(&old, &["run", "dev", "-p", "hi"], &path, "").status.success());
    let was = encoded(&old);
    std::fs::write(old.join(".claude-env-dev/projects").join(&was).join("0a1b.jsonl"), "{}\n").unwrap();
    std::fs::create_dir_all(new.parent().unwrap()).unwrap();
    std::fs::rename(&old, &new).unwrap();

    let out = cli.ok(&new, &["restore", "dev"]);
    assert!(out.contains("moved here from"), "{out}");
    let projects = new.join(".claude-env-dev/projects");
    assert!(projects.join(encoded(&new)).join("0a1b.jsonl").is_file() && !projects.join(&was).exists());
}

#[cfg(unix)]
#[test]
fn a_copied_project_leaves_the_first_ones_memory_under_its_own_path() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let (old, copy) = (root.path().join("app"), root.path().join("app2"));
    std::fs::create_dir_all(&old).unwrap();
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(&old, &["add", "dev", "--model", "opus"]);
    assert!(cli.run_claude(&old, &["run", "dev", "-p", "hi"], &path, "").status.success());
    let was = encoded(&old);
    assert!(Command::new("cp").arg("-r").arg(&old).arg(&copy).status().unwrap().success());
    let out = cli.run_claude(&copy, &["run", "dev", "-p", "hi"], &path, "");
    assert!(out.status.success() && !String::from_utf8_lossy(&out.stderr).contains("moved here from"));
    assert!(copy.join(".claude-env-dev/projects").join(&was).is_dir());
}

#[cfg(unix)]
#[test]
fn an_external_mirror_is_the_first_projects_only() {
    let cli = Cli::new();
    let (a, b, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::create_dir(root.path().join(".git")).unwrap();
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(a.path(), &["add", "dev", "--model", "opus", "--role", "local"]);
    cli.ok(a.path(), &["edit", "dev", "--mirror-dir", root.path().to_str().unwrap()]);
    let memory = |p: &Path| p.join(".claude-env-dev/projects").join(encoded(p)).join("memory");
    assert!(cli.run_claude(a.path(), &["run", "dev", "-p", "hi"], &path, "").status.success());
    std::fs::write(memory(a.path()).join("a.md"), "project a").unwrap();
    std::fs::write(a.path().join("dev.HANDOFF.md"), "resume a").unwrap();
    assert!(cli.run_claude(a.path(), &["run", "dev", "-p", "hi"], &path, "").status.success());
    assert!(root.path().join("dev/memory/a.md").is_file());

    // The second project neither takes the first one's mirror nor writes into it.
    let out = cli.run_claude(b.path(), &["run", "dev", "-p", "hi"], &path, "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && err.contains("keeps no mirror here"), "{err}");
    assert!(!memory(b.path()).join("a.md").exists() && !b.path().join("dev.HANDOFF.md").exists(), "{err}");
    std::fs::write(memory(b.path()).join("b.md"), "project b").unwrap();
    assert!(cli.run_claude(b.path(), &["run", "dev", "-p", "hi"], &path, "").status.success());
    assert!(!root.path().join("dev/memory/b.md").exists());
    let no = cli.err(b.path(), &["restore", "dev"]);
    assert!(no.contains("keeps no mirror here") && no.contains("then aello edit <other name> --mirror-dir"), "{no}");
    // Nor does its /sync send the agent there.
    let sync = |p: &Path| std::fs::read_to_string(p.join(".claude-env-dev/skills/sync/SKILL.md")).unwrap();
    assert!(sync(b.path()).contains("4. **Mirror.** Skip it") && sync(a.path()).contains("4. **Mirror.** Run `aello mirror`"));

    let out = cli.run_claude(a.path(), &["run", "dev", "-p", "hi"], &path, "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && !err.contains("Taken from") && !err.contains("keeps no mirror"), "{err}");
    assert!(!memory(a.path()).join("b.md").exists());

    // The first project moves: it is still the first, and the second still is not.
    let moved = a.path().join("moved");
    let keep: Vec<_> = std::fs::read_dir(a.path()).unwrap().flatten().map(|e| e.path()).collect();
    std::fs::create_dir(&moved).unwrap();
    for p in keep {
        std::fs::rename(&p, moved.join(p.file_name().unwrap())).unwrap();
    }
    let out = cli.run_claude(&moved, &["run", "dev", "-p", "hi"], &path, "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && err.contains("moved here from") && !err.contains("keeps no mirror"), "{err}");
    let out = cli.run_claude(b.path(), &["run", "dev", "-p", "hi"], &path, "");
    assert!(String::from_utf8_lossy(&out.stderr).contains("keeps no mirror here"));
    assert!(!root.path().join("dev/memory/b.md").exists());

    // Moved again, and restored before it is run: still the owner.
    let moved2 = a.path().join("moved2");
    std::fs::rename(&moved, &moved2).unwrap();
    let (ok, restored) = cli.run(&moved2, &["restore", "dev"]);
    assert!(ok && restored.contains("moved here from") && !restored.contains("keeps no mirror"), "{restored}");
    let moved = moved2;

    // Archiving the owner keeps a copy of its mirror; the owner is asked before its env leaves.
    let archived = cli.ok(&moved, &["archive", "dev", "--yes", "--project", moved.to_str().unwrap()]);
    assert!(archived.contains("Copied the mirror") && cli.config.path().join("archive/dev/mirror/memory/a.md").is_file(), "{archived}");
}

#[cfg(unix)]
#[test]
fn run_places_the_env_and_passes_claudes_exit_code() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (_bin, path) = stub_claude("echo \"$CLAUDE_CONFIG_DIR\"\nexit 3");
    cli.ok(cwd.path(), &["add", "demo", "--model", "opus"]);
    let out = cli.run_claude(cwd.path(), &["run", "demo"], &path, "");
    assert_eq!(out.status.code(), Some(3), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).trim_end().ends_with(".claude-env-demo"));
    assert!(cwd.path().join(".claude-env-demo/settings.json").is_file());
    let reg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(cli.config.path().join("placements.json")).unwrap()).unwrap();
    assert_eq!(reg["demo"][0].as_str(), spelled(cwd.path()).to_str(), "{reg}");
}

#[cfg(unix)]
#[test]
fn run_in_a_repo_subdir_says_where_the_root_is() {
    let cli = Cli::new();
    let repo = tempfile::tempdir().unwrap();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(repo.path()).status().unwrap().success());
    let sub = repo.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    let (_bin, path) = stub_claude("exit 0");
    cli.ok(&sub, &["add", "dev", "--model", "opus", "--role", "local"]);
    let out = cli.run_claude(&sub, &["run", "dev", "-p", "hi"], &path, "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && err.contains("is inside the git repo"), "{err}");
    // Only the run that scaffolds says it.
    let out = cli.run_claude(&sub, &["run", "dev", "-p", "hi"], &path, "");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("is inside the git repo"));
}

#[test]
fn archive_and_unarchive_with_relative_project() {
    let cli = Cli::new();
    let work = tempfile::tempdir().unwrap();
    let p = work.path().join("proj");
    let db = cli.config.path().join("db");
    std::fs::create_dir_all(p.join(".claude-env-Dev")).unwrap();
    std::fs::create_dir_all(db.join("proj/Dev")).unwrap();
    std::fs::write(db.join("proj/Dev/t.jsonl"), "t").unwrap();
    cli.ok(&p, &["add", "Dev", "--model", "opus"]);
    let cfg = cli.config.path().join("config.toml");
    let text = std::fs::read_to_string(&cfg).unwrap();
    std::fs::write(&cfg, format!("contextdb = '{}'\n{text}", db.display())).unwrap();

    cli.ok(&p, &["archive", "Dev", "--project", ".", "--yes"]);
    let a = cli.config.path().join("archive/Dev");
    assert!(a.join("contextdb-proj/Dev/t.jsonl").exists() && !db.join("proj/Dev").exists());
    let origin = std::fs::read_to_string(a.join("ORIGIN")).unwrap();
    assert!(origin.starts_with(&format!("project={}  ", spelled(&p).display())), "{origin}");

    cli.ok(work.path(), &["unarchive", "Dev", "--project", "./proj"]);
    assert!(p.join(".claude-env-Dev").is_dir() && db.join("proj/Dev/t.jsonl").exists());
    let reg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(cli.config.path().join("placements.json")).unwrap()).unwrap();
    assert_eq!(reg["Dev"], serde_json::json!([spelled(&p)]));
}

#[test]
fn archive_refuses_project_without_env() {
    let cli = Cli::new();
    let (p, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::create_dir(p.path().join(".claude-env-web")).unwrap();
    cli.ok(p.path(), &["add", "web", "--model", "opus"]);
    let e = cli.err(p.path(), &["archive", "web", "--project", other.path().to_str().unwrap(), "--yes"]);
    assert!(e.contains("'web' is not placed in"), "{e}");
    assert!(cli.ok(p.path(), &["list"]).contains("web"));
    assert!(p.path().join(".claude-env-web").is_dir() && !cli.config.path().join("archive/web").exists());
}

#[cfg(unix)]
#[test]
fn archive_reads_one_project_under_two_spellings_as_one() {
    let cli = Cli::new();
    let root = tempfile::tempdir().unwrap();
    let p = root.path().join("p");
    std::fs::create_dir_all(p.join(".claude-env-web")).unwrap();
    let registry = cli.config.path().join("placements.json");
    std::fs::write(&registry, serde_json::json!({ "web": [root.path().join("p/../p")] }).to_string()).unwrap();
    cli.ok(&p, &["add", "web", "--model", "opus"]);
    let out = cli.ok(&p, &["archive", "web"]);
    assert!(out.contains(&format!("move its env from {}", spelled(&p).display())) && out.contains("Cancelled."), "{out}");
}

#[cfg(unix)]
#[test]
fn a_stale_registry_keeps_a_project_that_is_away() {
    let cli = Cli::new();
    let (cwd, away) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    // Outside home, where the search does not look: a drive that is not mounted right now.
    let project = away.path().join("proj");
    let registry = cli.config.path().join("placements.json");
    std::fs::write(&registry, serde_json::json!({ "web": [&project] }).to_string()).unwrap();
    cli.ok(cwd.path(), &["add", "web", "--model", "opus"]);
    // No --yes and no stdin: it looks for the env, finds none, then cancels.
    let out = cli.ok(cwd.path(), &["archive", "web"]);
    assert!(out.contains("Archive 'web' to") && out.contains("Cancelled."), "{out}");
    let reg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&registry).unwrap()).unwrap();
    assert_eq!(reg["web"], serde_json::json!([&project]), "{reg}");
    // Back again: a rename still moves its env.
    std::fs::create_dir_all(project.join(".claude-env-web")).unwrap();
    cli.ok(cwd.path(), &["edit", "web", "--rename", "w2"]);
    assert!(project.join(".claude-env-w2").is_dir() && !project.join(".claude-env-web").exists());
}

#[cfg(unix)]
#[test]
fn archive_finds_a_moved_project_when_the_registry_is_stale() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let moved = cli.config.path().join("work/p1b");
    std::fs::create_dir_all(moved.join(".claude-env-web")).unwrap();
    std::fs::write(cli.config.path().join("placements.json"), serde_json::json!({ "web": [cli.config.path().join("work/p1")] }).to_string())
        .unwrap();
    cli.ok(cwd.path(), &["add", "web", "--model", "opus"]);
    cli.ok(cwd.path(), &["archive", "web", "--yes"]);
    assert!(cli.config.path().join("archive/web/env").is_dir() && !moved.join(".claude-env-web").exists());
}

#[cfg(unix)]
#[test]
fn empty_archive_dir_counts_as_unset() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "demo", "--model", "opus"]);
    let out = Command::new(env!("CARGO_BIN_EXE_aello"))
        .args(["archive", "demo", "--yes"])
        .current_dir(cwd.path())
        .env("AELLO_CONFIG_DIR", cli.config.path())
        .env("HOME", cli.config.path())
        .env_remove("CLAUDE_CONFIG_DIR")
        .env("AELLO_ARCHIVE_DIR", "")
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(cli.config.path().join("archive/aello-envs/demo/blueprint.toml").exists());
    assert!(!cwd.path().join("demo").exists());
}

#[test]
fn search_reads_and_prune_trims_the_session_archive() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let db = cli.config.path().join("db");
    std::fs::write(cli.config.path().join("config.toml"), format!("contextdb = '{}'\n", db.display())).unwrap();
    assert!(cli.ok(cwd.path(), &["search", "tunnel"]).contains("No archived transcripts under"));
    assert!(cli.ok(cwd.path(), &["prune", "30"]).contains("No archived sessions under"));

    let env = db.join("proj").join("dev");
    let old = |f: &str| env.join(format!("20200101_100000_aaaaaaaa_{f}"));
    std::fs::create_dir_all(old("subagents")).unwrap();
    std::fs::write(old("subagents").join("agent-1.jsonl"), "{}\n").unwrap();
    std::fs::write(old("end.jsonl"), "{}\n").unwrap();
    std::fs::write(
        old("transcript.jsonl"),
        "{\"type\":\"user\",\"message\":{\"content\":\"open the WireGuard Tunnel\\nto \\\"edge\\\"\"}}\nnot json: tunnel\n",
    )
    .unwrap();
    let recent = env.join("29990101_000000_bbbbbbbb_transcript.jsonl");
    std::fs::write(
        &recent,
        "{\"type\":\"assistant\",\"message\":{\"content\":[{\"type\":\"text\",\"text\":\"The tunnel is up.\"},{\"type\":\"tool_use\",\"input\":{\"command\":\"wg show\"}}]}}\n",
    )
    .unwrap();

    // Newest first, who said it, the text around the match on one line; a line that is not JSON is skipped.
    let out = cli.ok(cwd.path(), &["search", "TUNNEL"]);
    let at = |needle: &str| out.find(needle).unwrap_or_else(|| panic!("no `{needle}` in:\n{out}"));
    assert!(at("2999-01-01 00:00  proj/dev  bbbbbbbb  1 hit") < at("2020-01-01 10:00  proj/dev  aaaaaaaa  1 hit"), "{out}");
    at("  claude: The tunnel is up.");
    at("  user: open the WireGuard Tunnel to \"edge\"");
    at("2 hits in 2 of 2 archived transcripts under");
    assert!(cli.ok(cwd.path(), &["search", "\"edge\""]).contains("1 hit in 1 of 2 archived transcripts"));
    assert!(cli.ok(cwd.path(), &["search", "wg show"]).contains("  tool: "));
    assert!(cli.ok(cwd.path(), &["search", "nowhere"]).contains("No match for \"nowhere\" in 2 archived transcripts under"));

    // A stamped file that is not one of the hook's three is the user's, and a linked folder is not the archive.
    let photo = env.join("20100101_120000_IMG_0001.jpg");
    std::fs::write(&photo, "x").unwrap();
    let outside = cli.config.path().join("outside");
    std::fs::create_dir_all(outside.join("env")).unwrap();
    let linked = outside.join("env/20100101_000000_cccccccc_transcript.jsonl");
    std::fs::write(&linked, "{}\n").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, db.join("linked")).unwrap();

    // prune asks first; a closed stdin is a no.
    let out = cli.ok(cwd.path(), &["prune", "30"]);
    assert!(out.contains("2 archived sessions under") && out.contains("1 session older than 30 days") && out.contains("Cancelled."), "{out}");
    assert!(old("transcript.jsonl").exists());
    let out = cli.ok(cwd.path(), &["prune", "30", "--yes"]);
    assert!(out.contains("Deleted 1 session"), "{out}");
    for f in ["transcript.jsonl", "end.jsonl", "subagents"] {
        assert!(!old(f).exists(), "{f}");
    }
    assert!(recent.exists() && photo.exists() && linked.exists());
    assert!(cli.ok(cwd.path(), &["prune", "30"]).contains("Nothing older than 30 days among the 1 archived session under"));
}

/// One transcript that cannot be opened is named and skipped; the rest is still searched.
#[cfg(unix)]
#[test]
fn search_skips_a_transcript_it_cannot_read() {
    use std::os::unix::fs::PermissionsExt;
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let db = cli.config.path().join("db");
    std::fs::write(cli.config.path().join("config.toml"), format!("contextdb = '{}'\n", db.display())).unwrap();
    let env = db.join("proj").join("dev");
    std::fs::create_dir_all(&env).unwrap();
    let line = "{\"type\":\"user\",\"message\":{\"content\":\"the needle is here\"}}\n";
    let (open, shut) = (env.join("20260101_100000_aaaaaaaa_transcript.jsonl"), env.join("20260102_100000_bbbbbbbb_transcript.jsonl"));
    std::fs::write(&open, line).unwrap();
    std::fs::write(&shut, line).unwrap();
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::File::open(&shut).is_ok() {
        return; // root reads anything
    }
    let out = cli.ok(cwd.path(), &["search", "needle"]);
    assert!(out.contains("1 hit in 1 of 2 archived transcripts") && out.contains("could not read"), "{out}");
}

#[test]
fn search_finds_quotes_and_backslashes_in_a_tool_call() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let db = cli.config.path().join("db");
    std::fs::write(cli.config.path().join("config.toml"), format!("contextdb = '{}'\n", db.display())).unwrap();
    let env = db.join("proj").join("dev");
    std::fs::create_dir_all(&env).unwrap();
    let call = serde_json::json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "input": {
        "command": "type C:\\Users\\example\\notes.txt && echo \"cargo test\"",
        "edits": [{"old_string": "a\\b"}, {"old_string": "C:\\Users\\example\\nested\\notes.txt"}],
    }}]}});
    std::fs::write(env.join("20200101_100000_aaaaaaaa_transcript.jsonl"), format!("{call}\n")).unwrap();
    for needle in ["C:\\Users\\example", "\"cargo test\"", "notes.txt"] {
        let out = cli.ok(cwd.path(), &["search", needle]);
        assert!(out.contains("  tool: type C:\\Users\\example\\notes.txt && echo \"cargo test\""), "{needle}: {out}");
    }
    // A nested key stays searchable, and a nested string value matches as written -- here a
    // Windows path with backslashes inside an edit's old_string, not only as re-escaped JSON.
    assert!(cli.ok(cwd.path(), &["search", "old_string"]).contains("1 hit"));
    let out = cli.ok(cwd.path(), &["search", "C:\\Users\\example\\nested"]);
    assert!(out.contains("1 hit") && out.contains("C:\\Users\\example\\nested\\notes.txt"), "{out}");
}

#[cfg(unix)]
#[test]
fn search_to_a_closed_pipe_does_not_panic() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    std::fs::write(cli.config.path().join("config.toml"), format!("contextdb = '{}'\n", cli.config.path().join("db").display())).unwrap();
    let out = Command::new("sh")
        .args(["-c", "(sleep 0.2; \"$0\" search tunnel) | true", env!("CARGO_BIN_EXE_aello")])
        .current_dir(cwd.path())
        .env("AELLO_CONFIG_DIR", cli.config.path())
        .env("HOME", cli.config.path())
        .env_remove("CLAUDE_CONFIG_DIR")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!err.contains("panicked"), "{err}");
}

#[test]
fn unarchive_returns_to_a_project_path_holding_a_space() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let p = cwd.path().join("my proj");
    std::fs::create_dir_all(p.join(".claude-env-demo")).unwrap();
    cli.ok(&p, &["add", "demo", "--model", "opus"]);
    cli.ok(&p, &["archive", "demo", "--yes"]);
    cli.ok(cwd.path(), &["unarchive", "demo"]);
    assert!(p.join(".claude-env-demo").is_dir());
}

#[test]
fn unarchive_renamed_archive_uses_dir_name() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let p = cwd.path();
    let (proj, db) = (p.file_name().unwrap().to_string_lossy().into_owned(), cli.config.path().join("db"));
    std::fs::write(cli.config.path().join("config.toml"), format!("contextdb = '{}'\n", db.display())).unwrap();
    std::fs::create_dir(p.join(".claude-env-dev")).unwrap();
    std::fs::write(p.join("dev.HANDOFF.md"), "handoff").unwrap();
    std::fs::write(p.join("dev.NOTE.md"), "note").unwrap();
    std::fs::create_dir_all(db.join(&proj).join("dev")).unwrap();
    std::fs::write(db.join(&proj).join("dev/t.jsonl"), "t").unwrap();
    cli.ok(p, &["add", "dev", "--model", "opus"]);
    cli.ok(p, &["archive", "dev", "--yes"]);
    let arch = cli.config.path().join("archive");
    std::fs::rename(arch.join("dev"), arch.join("dev-old")).unwrap();
    cli.ok(p, &["add", "dev", "--model", "opus"]);
    let out = cli.ok(p, &["unarchive", "dev-old"]);
    assert!(p.join(".claude-env-dev-old").is_dir());
    // The root notes and transcripts carry the old name in the archive and the new one back home.
    assert_eq!(std::fs::read_to_string(p.join("dev-old.HANDOFF.md")).unwrap(), "handoff");
    assert_eq!(std::fs::read_to_string(p.join("dev-old.NOTE.md")).unwrap(), "note");
    assert!(db.join(&proj).join("dev-old/t.jsonl").exists() && !p.join("dev.NOTE.md").exists());
    assert!(!arch.join("dev-old").exists() && !out.contains("Left "), "{out}");
    let list = cli.ok(p, &["list"]);
    let names: Vec<&str> = list.lines().skip(1).filter_map(|l| l.split_whitespace().next()).collect();
    assert_eq!(names, ["dev", "dev-old"], "{list}");
    cli.ok(p, &["edit", "dev-old", "--effort", "low"]);
}

#[test]
fn unarchive_refuses_invalid_dir_name() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let a = cli.config.path().join("archive/dev.old");
    std::fs::create_dir_all(a.join("mirror")).unwrap();
    std::fs::write(a.join("mirror/blueprint.toml"), "model = \"opus\"\neffort = \"high\"\nrole = \"maintainer\"\n").unwrap();
    cli.ok(cwd.path(), &["add", "web", "--model", "opus"]);
    let cfg = std::fs::read_to_string(cli.config.path().join("config.toml")).unwrap();
    cli.err(cwd.path(), &["unarchive", "dev.old", "--project", cwd.path().to_str().unwrap()]);
    assert_eq!(std::fs::read_to_string(cli.config.path().join("config.toml")).unwrap(), cfg);
    assert!(!cwd.path().join(".claude-env-dev.old").exists() && a.join("mirror/blueprint.toml").exists());
}

#[test]
fn unarchive_reads_a_hand_made_archive() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let a = cli.config.path().join("archive/7labdev");
    std::fs::create_dir_all(a.join("mirror")).unwrap();
    std::fs::create_dir_all(a.join("env")).unwrap();
    std::fs::write(a.join("mirror/blueprint.toml"), "model = \"opus\"\neffort = \"high\"\nrole = \"maintainer\"\nclaude_md = \"coder\"\n").unwrap();
    std::fs::write(a.join("ORIGIN"), "project=7lab  repo=github.com/x/7lab  clone=/old/7lab  retired=2026-10-14\n").unwrap();
    assert!(cli.ok(cwd.path(), &["archive"]).contains("retired 2026-10-14"));
    let e = cli.err(cwd.path(), &["unarchive", "7labdev"]);
    assert!(e.contains("Pass --project") && e.contains("/old/7lab"), "{e}");
    let target = cwd.path().display().to_string();
    cli.ok(cwd.path(), &["unarchive", "7labdev", "--project", &target]);
    assert!(cwd.path().join(".claude-env-7labdev").is_dir());
    assert!(cwd.path().join("claude-internal/7labdev/blueprint.toml").exists());
    assert!(cli.ok(cwd.path(), &["list"]).contains("7labdev"));
}

#[test]
fn unarchive_never_takes_a_path_persona_from_the_mirror() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let a = cli.config.path().join("archive/dev");
    std::fs::create_dir_all(a.join("mirror")).unwrap();
    std::fs::write(cwd.path().join("secret"), "SECRET-MATERIAL").unwrap();
    let persona = cwd.path().join("secret").display().to_string();
    std::fs::write(a.join("mirror/blueprint.toml"), format!("model = \"opus\"\neffort = \"high\"\nrole = \"maintainer\"\nclaude_md = '{persona}'\n")).unwrap();
    cli.ok(cwd.path(), &["unarchive", "dev", "--project", cwd.path().to_str().unwrap()]);
    let list = cli.ok(cwd.path(), &["list"]);
    assert!(list.contains("custom") && !list.contains("secret"), "{list}");
}

#[test]
fn init_re_asks_a_bad_answer_instead_of_failing_at_the_end() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    // A preset token keeps `init` away from `claude setup-token`.
    std::fs::write(cli.config.path().join("config.toml"), "oauth_token = \"sk-ant-test\"\n").unwrap();
    let (ok, out) = cli.run_with_stdin(cwd.path(), &["init"], "bad name\ndev\ngpt\nhaiku\nnope.md\nnone\nboss\nstandalone\n");
    assert!(ok, "{out}");
    assert!(out.contains("unknown model 'gpt'") && out.contains("pick maintainer"), "{out}");
    let list = cli.ok(cwd.path(), &["list"]);
    assert!(list.contains("dev") && list.contains("haiku") && list.contains("standalone"), "{list}");
}

#[cfg(unix)]
#[test]
fn login_refuses_a_paste_that_is_not_a_token() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (_bin, path) = stub_claude("echo 'Open this URL to log in'");
    let cfg = cli.config.path().join("config.toml");
    let out = cli.run_claude(cwd.path(), &["login"], &path, "n\nunknown\n");
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("nothing saved"));
    assert!(!std::fs::read_to_string(&cfg).unwrap_or_default().contains("oauth_token"));
    let token = ["sk-ant-oat01-", "PASTED0123456789abcdef"].concat();
    let out = cli.run_claude(cwd.path(), &["login"], &path, &format!("{token}\nunknown\n"));
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(std::fs::read_to_string(&cfg).unwrap().contains(&token));
    // No answer to the plan question (stdin ended): the login is saved, so that is not a failure.
    let out = cli.run_claude(cwd.path(), &["login"], &path, &format!("{token}\n"));
    assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("aello plan <plan>"), "{out:?}");
}

#[test]
fn plan_reads_back_and_says_who_asks() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    assert!(cli.ok(cwd.path(), &["plan"]).contains("not set (aello run will ask)"));
    cli.ok(cwd.path(), &["plan", "ultra"]);
    assert_eq!(cli.ok(cwd.path(), &["plan"]).trim(), "ultra");
    cli.ok(cwd.path(), &["plan", "max-20x"]); // the old name, kept
    assert_eq!(cli.ok(cwd.path(), &["plan"]).trim(), "ultra");
    cli.err(cwd.path(), &["plan", "gold"]);
}

#[test]
fn config_shows_and_sets_keys_but_never_the_token() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    let cfg = cli.config.path().join("config.toml");
    let text = std::fs::read_to_string(&cfg).unwrap();
    std::fs::write(&cfg, format!("oauth_token = \"sk-ant-oat01-SECRET\"\n{text}")).unwrap();

    cli.ok(cwd.path(), &["config", "machine", "laptop-main"]);
    cli.ok(cwd.path(), &["config", "machines.vps.note", "ssh vps aello note {env} --from {from}"]);
    assert_eq!(cli.ok(cwd.path(), &["config", "machines.vps.note"]).trim(), "ssh vps aello note {env} --from {from}");
    let all = cli.ok(cwd.path(), &["config"]);
    assert!(!all.contains("SECRET") && all.contains("oauth_token = \"<hidden>\"") && all.contains("machine = \"laptop-main\""), "{all}");
    assert!(!cli.ok(cwd.path(), &["config", "oauth_token"]).contains("SECRET"));
    assert!(cli.err(cwd.path(), &["config", "oauth_token", "x"]).contains("aello login"));
    assert!(cli.err(cwd.path(), &["config", "--unset", "oauth_token"]).contains("aello login"));
    assert!(cli.err(cwd.path(), &["config", "colour", "red"]).contains("no config key `colour`"));
    assert!(cli.err(cwd.path(), &["config", "plan", "gold"]).contains("`plan`"));
    assert!(cli.err(cwd.path(), &["config", "blueprints.model", "x"]).contains("aello edit"));
    // A relative archive path would be read against each session's cwd: it is stored absolute.
    let said = cli.ok(cwd.path(), &["config", "contextdb", "rel-db"]);
    let stored = cli.ok(cwd.path(), &["config", "contextdb"]);
    assert!(said.starts_with(&format!("contextdb = {} ", stored.trim())), "{said}");
    assert!(Path::new(stored.trim()).is_absolute() && stored.trim().ends_with("rel-db"), "{stored}");
    assert!(cli.err(cwd.path(), &["config", "contextdb", ""]).contains("--unset contextdb"));
    // An empty machine name would sign routed notes `<env>@`.
    assert!(cli.err(cwd.path(), &["config", "machine", ""]).contains("--unset machine"));
    // `plan` is an enum: the empty-value probe must not leak its internal placeholder.
    let out = cli.err(cwd.path(), &["config", "plan", ""]);
    assert!(out.contains("`plan` needs a value") && out.contains("--unset plan") && !out.contains("variant `x`"), "{out}");
    assert!(cli.err(cwd.path(), &["config", "nosuchkey", ""]).contains("no config key"));
    // The key the help names removes the machine: a machine is its route.
    cli.ok(cwd.path(), &["config", "machines.tmpbox.note", "true"]);
    assert!(cli.ok(cwd.path(), &["config", "--unset", "machines.tmpbox.note"]).contains("machines.tmpbox removed"));
    assert!(cli.err(cwd.path(), &["config", "machines.tmpbox"]).contains("is not set"));
    // One word must not drop every blueprint: `aello remove` asks before it drops one.
    assert!(cli.err(cwd.path(), &["config", "--unset", "blueprints"]).contains("aello remove"));
    assert!(cli.ok(cwd.path(), &["list"]).contains("dev"));

    cli.ok(cwd.path(), &["config", "--unset", "machines.vps"]);
    let text = std::fs::read_to_string(&cfg).unwrap();
    assert!(text.contains("sk-ant-oat01-SECRET") && !text.contains("[machines") && text.contains("name = \"dev\""), "{text}");
}

#[cfg(unix)]
#[test]
fn an_empty_config_dir_counts_as_unset() {
    let (cwd, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let aello = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_aello"))
            .args(args)
            .current_dir(cwd.path())
            .env("AELLO_CONFIG_DIR", "")
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path().join("xdg"))
            .env_remove("CLAUDE_CONFIG_DIR")
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    aello(&["add", "demo", "--model", "opus"]);
    assert!(!cwd.path().join("config.toml").exists());
    assert!(aello(&["list"]).contains("demo"));
}

#[test]
fn persona_replaces_the_text_counts_generations_and_flips_to_custom() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let env = cwd.path().join(".claude-env-demo");
    std::fs::create_dir(&env).unwrap();
    std::fs::write(cwd.path().join("empty.md"), "  \n").unwrap();
    std::fs::write(cwd.path().join("me.md"), "# me\n").unwrap();
    cli.ok(cwd.path(), &["add", "demo", "--model", "opus", "--claude-md", "coder"]);

    let out = cli.err(cwd.path(), &["persona", "demo", "--from", "empty.md"]);
    assert!(out.contains("refusing to blank"), "{out}");
    assert!(!env.join("CLAUDE.md").exists());
    assert!(cli.err(cwd.path(), &["persona", "demo"]).contains("no persona at"));
    let out = cli.ok(cwd.path(), &["persona", "demo", "--from", "me.md"]);
    assert!(out.contains("a project it has not run in yet starts with no persona"), "{out}");
    let out = cli.ok(cwd.path(), &["persona", "demo"]);
    assert!(out.contains("persona gen1 ") && out.contains("no persona in the mirror"), "{out}");
    let mirror = cwd.path().join("claude-internal/demo");
    std::fs::create_dir_all(&mirror).unwrap();
    std::fs::write(mirror.join("persona.CLAUDE.md"), "# me\r\n").unwrap();
    assert!(cli.ok(cwd.path(), &["persona", "demo"]).contains("same as the mirror"));
    let out = cli.ok(cwd.path(), &["persona", "demo", "--from", "me.md"]);
    assert!(out.contains("gen2") && out.contains(") written to "), "{out}");
    assert_eq!(std::fs::read_to_string(env.join("CLAUDE.md")).unwrap(), "# me\n");
    assert!(std::fs::read_to_string(env.join("persona.gen")).unwrap().starts_with("gen2 "));
    assert!(cli.ok(cwd.path(), &["list"]).contains("custom"));
    let out = cli.err(cwd.path(), &["persona", "demo", "--from", "me.md", "--project", "/nonexistent"]);
    assert!(out.contains("no env dir"), "{out}");
}

/// A headless run tells the hooks so: the resume note is for the next interactive session.
#[cfg(unix)]
#[test]
fn a_headless_run_is_marked_for_the_hooks() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (_bin, path) = stub_claude("echo \"headless=${AELLO_HEADLESS:-no}\"");
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    let out = cli.run_claude(cwd.path(), &["run", "dev", "-p", "hi"], &path, "");
    assert!(String::from_utf8_lossy(&out.stdout).contains("headless=1"), "{out:?}");
    let out = cli.run_claude(cwd.path(), &["run", "dev"], &path, "");
    assert!(String::from_utf8_lossy(&out.stdout).contains("headless=no"), "{out:?}");
}

/// A registry that does not parse is the user's to fix: it is not replaced.
#[cfg(unix)]
#[test]
fn an_unparseable_registry_is_left_alone() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    let reg = cli.config.path().join("placements.json");
    std::fs::write(&reg, "{ not json").unwrap();
    let out = cli.run_claude(cwd.path(), &["run", "dev", "-p", "hi"], &path, "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && err.contains("cannot be read as a placements list"), "{err}");
    assert_eq!(std::fs::read_to_string(&reg).unwrap(), "{ not json");
}

/// A rename cannot reach a project that is away: it says so, with what to do when it is back.
#[cfg(unix)]
#[test]
fn a_rename_names_the_project_it_could_not_reach() {
    let cli = Cli::new();
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(a.path(), &["add", "dev", "--model", "opus"]);
    for p in [a.path(), b.path()] {
        assert!(cli.run_claude(p, &["run", "dev", "-p", "hi"], &path, "").status.success());
    }
    std::fs::rename(b.path().join(".claude-env-dev"), b.path().join("away")).unwrap();
    let said = cli.ok(a.path(), &["edit", "dev", "--rename", "dev2"]);
    assert!(said.contains(&format!("{} ran 'dev' and holds no env dir now", spelled(b.path()).display())), "{said}");
    assert!(said.contains(".claude-env-dev to .claude-env-dev2 by hand"), "{said}");
    // The project it did rename is not one it could not reach.
    assert!(!said.contains(&format!("{} ran 'dev'", spelled(a.path()).display())), "{said}");
}

/// A project that moved while its env was archived gets its memory and sessions back at the new path.
#[cfg(unix)]
#[test]
fn unarchive_into_a_moved_project_brings_its_memory_along() {
    let cli = Cli::new();
    let parent = tempfile::tempdir().unwrap();
    let (qa, qa2) = (parent.path().join("qa"), parent.path().join("qa2"));
    std::fs::create_dir(&qa).unwrap();
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(&qa, &["add", "arc", "--model", "opus", "--role", "local"]);
    assert!(cli.run_claude(&qa, &["run", "arc", "-p", "hi"], &path, "").status.success());
    let memory = |p: &Path| p.join(".claude-env-arc/projects").join(encoded(p)).join("memory");
    std::fs::create_dir_all(memory(&qa)).unwrap();
    std::fs::write(memory(&qa).join("precious.md"), "kept").unwrap();
    cli.ok(&qa, &["archive", "arc", "--yes"]);
    let was = spelled(&qa);
    std::fs::rename(&qa, &qa2).unwrap();
    // The mirror moved with the project: the archive's copy of it is not a leftover.
    let said = cli.ok(&qa2, &["unarchive", "arc", "--project", qa2.to_str().unwrap()]);
    assert!(said.contains("moved here from") && !said.contains("Kept the archived mirror") && !said.contains("Left "), "{said}");
    assert_eq!(std::fs::read_to_string(memory(&qa2).join("precious.md")).unwrap(), "kept");
    // The folder it left is not a place it runs in.
    let reg = std::fs::read_to_string(cli.config.path().join("placements.json")).unwrap();
    assert!(!reg.contains(&format!("{}\"", was.display())), "{reg}");
    assert!(cli.run_claude(&qa2, &["run", "arc", "-p", "hi"], &path, "").status.success());
    assert_eq!(std::fs::read_to_string(memory(&qa2).join("precious.md")).unwrap(), "kept");
    cli.ok(&qa2, &["archive", "arc", "--yes"]);
}

/// Unarchived into another project while the one it left still stands, an env starts without that project's memory.
#[cfg(unix)]
#[test]
fn unarchive_into_another_project_leaves_the_first_ones_memory() {
    let cli = Cli::new();
    let parent = tempfile::tempdir().unwrap();
    let (a, c) = (parent.path().join("a"), parent.path().join("c"));
    for p in [&a, &c] {
        std::fs::create_dir(p).unwrap();
    }
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(&a, &["add", "arc", "--model", "opus"]);
    assert!(cli.run_claude(&a, &["run", "arc", "-p", "hi"], &path, "").status.success());
    let memory = |at: &Path, of: &Path| at.join(".claude-env-arc/projects").join(encoded(of)).join("memory");
    std::fs::create_dir_all(memory(&a, &a)).unwrap();
    std::fs::write(memory(&a, &a).join("about-a.md"), "a's").unwrap();
    cli.ok(&a, &["archive", "arc", "--yes"]);
    let said = cli.ok(&c, &["unarchive", "arc", "--project", c.to_str().unwrap()]);
    assert!(!said.contains("moved here from"), "{said}");
    let out = cli.run_claude(&c, &["run", "arc", "-p", "hi"], &path, "");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && !err.contains("moved here from"), "{err}");
    assert!(memory(&c, &a).join("about-a.md").exists() && !memory(&c, &c).join("about-a.md").exists());
}

/// The archived copy of the origin project's own mirror is not the target project's to take.
#[cfg(unix)]
#[test]
fn unarchive_into_another_project_keeps_the_origins_mirror() {
    let cli = Cli::new();
    let parent = tempfile::tempdir().unwrap();
    let (a, c) = (parent.path().join("a"), parent.path().join("c"));
    for p in [&a, &c] {
        std::fs::create_dir(p).unwrap();
    }
    let (_bin, path) = stub_claude("echo reply");
    cli.ok(&a, &["add", "arc", "--model", "opus", "--role", "local"]);
    assert!(cli.run_claude(&a, &["run", "arc", "-p", "hi"], &path, "").status.success());
    let memory = |at: &Path, of: &Path| at.join(".claude-env-arc/projects").join(encoded(of)).join("memory");
    std::fs::create_dir_all(memory(&a, &a)).unwrap();
    std::fs::write(memory(&a, &a).join("about-a.md"), "a's").unwrap();
    // A second run mirrors the memory, so the archive's copy carries it.
    assert!(cli.run_claude(&a, &["run", "arc", "-p", "hi"], &path, "").status.success());
    assert!(a.join("claude-internal/arc/memory/about-a.md").is_file());
    cli.ok(&a, &["archive", "arc", "--yes"]);
    let said = cli.ok(&c, &["unarchive", "arc", "--project", c.to_str().unwrap()]);
    assert!(said.contains("Kept the archived mirror") && !said.contains("Moved mirror/ to"), "{said}");
    assert!(!c.join("claude-internal/arc").exists());
    assert!(cli.config.path().join("archive/arc/mirror/memory/about-a.md").is_file());
    let out = cli.run_claude(&c, &["run", "arc", "-p", "hi"], &path, "");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(memory(&c, &a).join("about-a.md").exists() && !memory(&c, &c).join("about-a.md").exists());
}

/// `aello init` with a blueprint already present says so and exits without running
/// claude or asking for a plan.
#[test]
fn init_exits_before_any_login_when_a_blueprint_exists() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    let out = Command::new(env!("CARGO_BIN_EXE_aello"))
        .arg("init")
        .current_dir(cwd.path())
        .env("AELLO_CONFIG_DIR", cli.config.path())
        .env("HOME", cli.config.path())
        .env("PATH", "")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("1 blueprint(s) already exist"), "{text}");
    assert!(!text.contains("setup-token") && !text.contains("Which Claude plan"), "{text}");
    assert!(cli.ok(cwd.path(), &["list"]).contains("dev"));
}

#[cfg(unix)]
#[test]
fn init_stops_after_a_cancelled_login_without_saving_a_blueprint() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (_bin, path) = stub_claude("exit 0");
    // `claude setup-token` prints no token; a blank paste cancels the login.
    let out = cli.run_claude(cwd.path(), &["init"], &path, "\n");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("Cancelled — nothing saved."), "{text}");
    assert!(cli.ok(cwd.path(), &["list"]).contains("No blueprints"), "{}", cli.ok(cwd.path(), &["list"]));
    assert!(!text.contains("First blueprint:"), "the wizard must not continue: {text}");
}

#[cfg(unix)]
#[test]
fn run_resume_accepts_a_blueprint_name_regardless_of_case() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (_bin, path) = stub_claude("echo \"args: $*\"");
    cli.ok(cwd.path(), &["add", "coder", "--model", "opus"]);
    let out = cli.run_claude(cwd.path(), &["run", "--resume", "CODER", "-p", "hi"], &path, "");
    let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && cwd.path().join(".claude-env-coder").is_dir(), "{text}");
    assert!(text.contains("--continue") && !text.contains("--resume CODER"), "{text}");
}

#[cfg(unix)]
#[test]
fn a_pass_through_headless_run_prints_no_update_notice() {
    use std::io::Write;
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (_bin, path) = stub_claude("echo \"headless=${AELLO_HEADLESS:-no}\"");
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    std::fs::write(cli.config.path().join("update-check.json"), format!("[{now},\"9.9.9\"]")).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_aello"))
        .args(["run", "dev", "--", "-p", "hi"])
        .current_dir(cwd.path())
        .env("AELLO_CONFIG_DIR", cli.config.path())
        .env("HOME", cli.config.path())
        .env_remove("CLAUDE_CONFIG_DIR")
        .env("PATH", &path)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"").unwrap();
    let out = child.wait_with_output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("headless=1"), "{text}");
    assert!(!text.contains("9.9.9 is out"), "a headless run checked for an update:\n{text}");
}

/// `aello restore` is for an env that exists; on a fresh clone `aello pull` places it.
#[test]
fn restore_refuses_when_no_env_dir_exists() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus"]);
    let out = cli.err(cwd.path(), &["restore", "dev"]);
    assert!(out.contains("no env dir at") && out.contains("aello pull"), "{out}");
    assert!(!cwd.path().join(".claude-env-dev").exists());
}

/// `aello mirror` must refuse a standalone blueprint instead of creating a mirror
/// the next run would delete again.
#[test]
fn mirror_refuses_a_standalone_blueprint() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "solo", "--model", "opus"]);
    let env = cwd.path().join(".claude-env-solo");
    std::fs::create_dir(&env).unwrap();
    std::fs::write(env.join(".aello.toml"), "name = \"solo\"\nmodel = \"opus\"\nrole = \"standalone\"\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_aello"))
        .arg("mirror")
        .current_dir(cwd.path())
        .env("AELLO_CONFIG_DIR", cli.config.path())
        .env("HOME", cli.config.path())
        .env("CLAUDE_CONFIG_DIR", &env)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(!out.status.success() && text.contains("standalone") && text.contains("no mirror"), "{text}");
    assert!(!cwd.path().join("claude-internal/solo").exists());
}

/// A `/sync` in an env with no `.aello-mirrored.json` must not delete the mirror's
/// unconsumed handoff as stale.
#[test]
fn mirror_with_no_sync_record_keeps_the_pulled_resume_note() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "dev", "--model", "opus", "--role", "local"]);
    let env = cwd.path().join(".claude-env-dev");
    std::fs::create_dir(&env).unwrap();
    std::fs::write(env.join(".aello.toml"), "name = \"dev\"\nmodel = \"opus\"\nrole = \"local\"\n").unwrap();
    let mirror = cwd.path().join("claude-internal/dev");
    std::fs::create_dir_all(&mirror).unwrap();
    std::fs::write(mirror.join("handoff.md"), "FROM THE OTHER DESK").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_aello"))
        .arg("mirror")
        .current_dir(cwd.path())
        .env("AELLO_CONFIG_DIR", cli.config.path())
        .env("HOME", cli.config.path())
        .env("CLAUDE_CONFIG_DIR", &env)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{text}");
    assert_eq!(std::fs::read_to_string(mirror.join("handoff.md")).unwrap(), "FROM THE OTHER DESK");
    assert!(!cwd.path().join("dev.HANDOFF.md").exists(), "a no-record launch takes nothing");
}

/// Changing `--mirror-dir` moves the old mirror, including in the same edit as a rename.
#[test]
fn edit_moves_the_mirror_when_its_root_or_name_changes() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    let (r1, r2) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    for r in [r1.path(), r2.path()] {
        std::fs::create_dir(r.join(".git")).unwrap();
    }
    cli.ok(cwd.path(), &["add", "old", "--model", "opus", "--role", "local"]);
    let env = cwd.path().join(".claude-env-old");
    std::fs::create_dir(&env).unwrap();
    std::fs::write(env.join(".aello.toml"), "name = \"old\"\nmodel = \"opus\"\nrole = \"local\"\n").unwrap();
    cli.ok(cwd.path(), &["edit", "old", "--mirror-dir", r1.path().to_str().unwrap()]);
    std::fs::create_dir_all(r1.path().join("old/memory")).unwrap();
    std::fs::write(r1.path().join("old/memory/only.md"), "mirror only").unwrap();
    let out = cli.ok(cwd.path(), &["edit", "old", "--rename", "new", "--mirror-dir", r2.path().to_str().unwrap()]);
    assert!(out.contains("Moved the env dir") && out.contains("Moved the mirror from"), "{out}");
    assert!(cwd.path().join(".claude-env-new").is_dir() && !env.exists());
    assert!(r2.path().join("new/memory/only.md").is_file() && !r1.path().join("old").exists());
    let inst = std::fs::read_to_string(cwd.path().join(".claude-env-new/.aello.toml")).unwrap();
    assert!(inst.contains(r2.path().to_str().unwrap()), "{inst}");

    // Changing only the root moves the mirror too.
    let r3 = tempfile::tempdir().unwrap();
    std::fs::create_dir(r3.path().join(".git")).unwrap();
    let out = cli.ok(cwd.path(), &["edit", "new", "--mirror-dir", r3.path().to_str().unwrap()]);
    assert!(out.contains("Moved the mirror from"), "{out}");
    assert!(r3.path().join("new/memory/only.md").is_file() && !r2.path().join("new").exists());
    assert!(std::fs::read_to_string(cwd.path().join(".claude-env-new/.aello.toml")).unwrap().contains(r3.path().to_str().unwrap()));
}

/// A rename whose old handoff would collide with an existing new-name handoff is
/// refused before config.toml or any env dir changes.
#[test]
fn edit_rename_refuses_a_root_note_collision_before_changing_config() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "a", "--model", "opus"]);
    std::fs::create_dir(cwd.path().join(".claude-env-a")).unwrap();
    std::fs::write(cwd.path().join("a.HANDOFF.md"), "a's note").unwrap();
    std::fs::write(cwd.path().join("b.HANDOFF.md"), "b's note").unwrap();
    let out = cli.err(cwd.path(), &["edit", "a", "--rename", "b"]);
    assert!(out.contains("b.HANDOFF.md") && out.contains("already exists"), "{out}");
    assert!(cli.ok(cwd.path(), &["list"]).contains("a "));
    assert!(cwd.path().join(".claude-env-a").is_dir() && !cwd.path().join(".claude-env-b").exists());
    assert_eq!(std::fs::read_to_string(cwd.path().join("a.HANDOFF.md")).unwrap(), "a's note");
}

/// Archive checks the mirror before moving anything: a stray file there must not
/// leave the env stranded in the archive with the blueprint still configured.
#[test]
fn archive_refuses_a_non_directory_mirror_before_moving_the_env() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "demo", "--model", "opus", "--role", "local"]);
    std::fs::create_dir(cwd.path().join(".claude-env-demo")).unwrap();
    std::fs::write(cwd.path().join(".claude-env-demo/history.jsonl"), "keep me").unwrap();
    std::fs::create_dir(cwd.path().join("claude-internal")).unwrap();
    std::fs::write(cwd.path().join("claude-internal/demo"), "a stray file").unwrap();
    let out = cli.err(cwd.path(), &["archive", "demo", "--yes"]);
    assert!(out.contains("claude-internal") && out.contains("not a directory"), "{out}");
    assert!(cwd.path().join(".claude-env-demo/history.jsonl").is_file(), "the env did not move");
    assert!(!cli.config.path().join("archive/demo").exists(), "no half-built archive");
    assert!(cli.ok(cwd.path(), &["list"]).contains("demo"));
}

/// Unarchive checks the project's mirror destination before moving env/ into it.
#[test]
fn unarchive_refuses_a_blocked_mirror_destination_before_moving_the_env() {
    let cli = Cli::new();
    let cwd = tempfile::tempdir().unwrap();
    cli.ok(cwd.path(), &["add", "demo", "--model", "opus", "--role", "local"]);
    std::fs::create_dir(cwd.path().join(".claude-env-demo")).unwrap();
    std::fs::write(cwd.path().join("demo.NOTE.md"), "waiting").unwrap();
    std::fs::create_dir_all(cwd.path().join("claude-internal/demo/memory")).unwrap();
    std::fs::write(cwd.path().join("claude-internal/demo/memory/keep.md"), "keep").unwrap();
    cli.ok(cwd.path(), &["archive", "demo", "--yes"]);
    // The archive left the original in-project mirror in place; replace claude-internal
    // with a regular file so moving the archived mirror back would fail.
    std::fs::remove_dir_all(cwd.path().join("claude-internal")).unwrap();
    std::fs::write(cwd.path().join("claude-internal"), "blocker").unwrap();
    let out = cli.err(cwd.path(), &["unarchive", "demo", "--project", cwd.path().to_str().unwrap()]);
    assert!(out.contains("claude-internal") && out.contains("not a directory"), "{out}");
    assert!(!cwd.path().join(".claude-env-demo").exists(), "the env did not move back yet");
    assert!(cli.config.path().join("archive/demo/env").is_dir(), "the archive is intact");
    assert!(cli.ok(cwd.path(), &["list"]).contains("No blueprints"), "the blueprint was not restored yet");
    std::fs::remove_file(cwd.path().join("claude-internal")).unwrap();
    let out = cli.ok(cwd.path(), &["unarchive", "demo", "--project", cwd.path().to_str().unwrap()]);
    assert!(out.contains("Unarchived 'demo'"), "{out}");
    assert!(cwd.path().join(".claude-env-demo").is_dir() && cwd.path().join("demo.NOTE.md").is_file());
    assert!(cli.ok(cwd.path(), &["list"]).contains("demo"));
}
