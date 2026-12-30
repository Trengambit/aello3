//! The runtime hooks through the real scripts: the guard's config path and git
//! rules, SessionStart's note announcement/seen state, and the handoff readers
//! (non-UTF-8 replaced, symlinks skipped). No project state is touched.

use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn python() -> &'static str {
    if cfg!(windows) {
        "python"
    } else {
        "python3"
    }
}

fn hook(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("hooks").join(name)
}

/// Run a hook with JSON on stdin. `AELLO_CONFIG_DIR` is removed unless a test sets
/// it, so the test machine's own config dir cannot leak into the default cases.
fn run(name: &str, input: &Value, env: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(python());
    cmd.arg(hook(name)).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    cmd.env_remove("AELLO_CONFIG_DIR");
    cmd.env_remove("AELLO_HEADLESS");
    for (k, v) in env {
        cmd.env(k, v);
    }
    let mut child = cmd.spawn().unwrap();
    child.stdin.take().unwrap().write_all(input.to_string().as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

fn stdout(name: &str, input: &Value, env: &[(&str, &str)]) -> String {
    let out = run(name, input, env);
    assert!(out.status.success(), "{name} failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn guard(tool: &str, input: Value, env: &[(&str, &str)]) -> bool {
    let out = run("guard.py", &json!({"tool_name": tool, "tool_input": input}), env);
    assert!(out.status.success(), "guard.py failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).contains("\"deny\"")
}

fn bash(cmd: &str, env: &[(&str, &str)]) -> bool {
    guard("Bash", json!({"command": cmd}), env)
}

#[test]
fn guard_matches_the_actual_config_dir_not_any_path_named_aello() {
    // A checkout or file named `aello` is not the config.
    assert!(!guard("Read", json!({"file_path": "/home/user/aello"}), &[]));
    assert!(!guard("Grep", json!({"pattern": "x", "path": "/home/user/aello"}), &[]));
    assert!(!guard("Grep", json!({"pattern": "x", "path": "/home/user/work/aello3/src"}), &[]));
    assert!(!guard("Read", json!({"file_path": "/home/user/work/aello3/config.toml"}), &[]));
    assert!(!bash("grep config.toml /home/user/aello", &[]));
    assert!(!bash("cat ~/.cargo/config.toml", &[]));

    // The default layouts still are (independent of whose home it is).
    for (tool, input) in [
        ("Read", json!({"file_path": "/home/user/.config/aello/config.toml"})),
        ("Edit", json!({"file_path": "/home/user/Library/Application Support/aello/config.toml"})),
        ("Read", json!({"file_path": r"C:\Users\example\AppData\Roaming\aello\config\config.toml"})),
        ("Grep", json!({"pattern": "machine", "path": "/home/user/.config/aello"})),
    ] {
        assert!(guard(tool, input, &[]), "{tool} default config path");
    }
    assert!(guard("Grep", json!({"pattern": "x", "path": "/home/user/.config"}), &[]), "a Grep on the config's parent");
    assert!(bash("head -3 ~/.config/aello/config.toml", &[]));
    assert!(bash("cd ~/.config/aello && cat config.toml", &[]));
    assert!(bash("grep -r token ~/.config/aello", &[]), "a search of the config dir reads the token");
    assert!(bash(r"Get-Content $env:APPDATA\aello\config\config.toml -TotalCount 4", &[]));

    // `AELLO_CONFIG_DIR` moves the token file, and the guard follows it.
    let cfg = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("project");
    std::fs::create_dir(&project).unwrap();
    let dir = cfg.path().to_str().unwrap();
    let file = cfg.path().join("config.toml");
    let file = file.to_str().unwrap();
    let env = [("AELLO_CONFIG_DIR", dir)];
    assert!(guard("Read", json!({"file_path": file}), &env));
    assert!(guard("Edit", json!({"file_path": file}), &env));
    assert!(guard("Grep", json!({"pattern": "x", "path": dir}), &env), "the config dir itself");
    assert!(bash(&format!("cat {file}"), &env));
    assert!(bash(&format!("cd {dir} && cat config.toml"), &env));
    assert!(bash(&format!("grep -r token {dir}"), &env), "a search of the overridden config dir");
    // A Grep of a parent would walk into it; a file beside config.toml is not the token.
    let parent = cfg.path().parent().unwrap().to_str().unwrap();
    assert!(guard("Grep", json!({"pattern": "x", "path": parent}), &env), "an ancestor of the config dir");
    assert!(!guard("Read", json!({"file_path": cfg.path().join("notes.jsonl")}), &env));
    assert!(!guard("Read", json!({"file_path": project.join("config.toml")}), &env));
    assert!(!guard("Read", json!({"file_path": project.join("aello")}), &env));
    assert!(!bash(&format!("grep config.toml {}", project.display()), &env));
}

#[test]
fn guard_allows_hooks_path_githooks_by_c_minus_c_and_keeps_the_old_rules() {
    for cmd in [
        "git -c core.hooksPath=.githooks commit -m x",
        "git -c core.hooksPath=\".githooks\" log -1",
        "git -c core.hooksPath=.githooks/ commit -m x",
        "git config core.hooksPath .githooks",
        "git config --get core.hooksPath",
    ] {
        assert!(!bash(cmd, &[]), "should pass: {cmd}");
    }
    for cmd in [
        "git -c core.hooksPath=/dev/null commit -m x",
        "git -c core.hooksPath=.githooksX commit -m x",
        "git -c core.hooksPath= commit -m x",
        "git config core.hooksPath /dev/null",
        "git config --unset core.hooksPath",
        "git --no-pager -c core.hooksPath=/dev/null commit -m x",
    ] {
        assert!(bash(cmd, &[]), "should be denied: {cmd}");
    }
    // Existing git rules, including the `git.exe` and pathspec spellings a Windows model writes.
    for cmd in [
        "git add -A",
        "git add -u",
        "git add .",
        "git add ./",
        "git add :/",
        "git add ':/'",
        "git.exe add -A",
        "git.exe commit -a -m x",
        "git commit -am x",
        "git commit -nm x",
        "git push -f origin main",
        "git push origin +main",
        "git clean -fdx",
        "git --work-tree . commit -a -m x",
        "git --work-tree=. commit -a -m x",
        "git --git-dir .git commit -a -m x",
        "git --work-tree /tmp/x add -A",
        "git -c user.name=\"A B\" commit -am x",
        "rm -rf .claude-env-dev",
        "echo hi > dev.NOTE.md",
        "git clean -x",
    ] {
        assert!(bash(cmd, &[]), "should be denied: {cmd}");
    }
    for cmd in [
        "git add src/a.rs",
        "git add ./src/a.rs",
        "git add :/src/a.rs",
        "git add .gitignore",
        "git add -- -Auth.txt",
        "git --work-tree /tmp/x add src/a.rs",
        "git --no-pager log -n 5",
        "git clean -nxd",
        "git rm -r --cached .claude-env-dev",
        "git commit -m \"docs: never use --no-verify\"",
        "git commit -uno -m x",
    ] {
        assert!(!bash(cmd, &[]), "should pass: {cmd}");
    }
}

fn env_with_note(dir: &Path, text: &str) -> (PathBuf, PathBuf) {
    let project = dir.join("proj");
    let env = project.join(".claude-env-dev");
    std::fs::create_dir_all(env.join("inbox")).unwrap();
    let note = project.join("dev.NOTE.md");
    std::fs::write(&note, text).unwrap();
    (project, env)
}

#[test]
fn session_start_announces_real_notes_once_and_marks_them_seen() {
    let dir = tempfile::tempdir().unwrap();
    let (project, env) = env_with_note(dir.path(), "> Inbox.\n\n## from ops — 2026-12-30 10:00 UTC\n\nhello\n");
    let c = env.to_str().unwrap();
    let envs = [("CLAUDE_CONFIG_DIR", c)];
    let start = stdout("session_start.py", &json!({"source": "startup"}), &envs);
    assert!(start.contains("Unread notes") && start.contains("from ops"), "{start}");
    assert!(env.join(".notes-seen").is_file(), "SessionStart recorded what it announced");
    let first = stdout("user_prompt_submit.py", &json!({}), &envs);
    assert!(!first.contains("New notes arrived"), "the first prompt must not repeat the boot announcement:\n{first}");
    let second = stdout("user_prompt_submit.py", &json!({}), &envs);
    assert!(!second.contains("New notes arrived"), "{second}");

    // A note appended after that is still news on the next prompt.
    std::thread::sleep(std::time::Duration::from_millis(20));
    let mut note = std::fs::OpenOptions::new().append(true).open(project.join("dev.NOTE.md")).unwrap();
    note.write_all(b"\n---\n\n## from reviewer \xe2\x80\x94 2026-12-30 11:00 UTC\n\nmore\n").unwrap();
    drop(note);
    let later = stdout("user_prompt_submit.py", &json!({}), &envs);
    assert!(later.contains("New notes arrived"), "{later}");
}

#[test]
fn an_empty_or_headingless_note_file_is_not_an_unread_note() {
    for text in ["", "just a line with no sender heading\n"] {
        let dir = tempfile::tempdir().unwrap();
        let (_project, env) = env_with_note(dir.path(), text);
        let c = env.to_str().unwrap();
        let envs = [("CLAUDE_CONFIG_DIR", c)];
        let start = stdout("session_start.py", &json!({"source": "startup"}), &envs);
        assert!(!start.contains("Unread notes"), "{text:?}:\n{start}");
        assert!(!start.contains("from unknown"), "{text:?}:\n{start}");
        let prompt = stdout("user_prompt_submit.py", &json!({}), &envs);
        assert!(!prompt.contains("New notes arrived"), "{text:?}:\n{prompt}");
    }
}

#[test]
fn a_non_utf8_handoff_is_replaced_not_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("proj");
    let env = project.join(".claude-env-dev");
    std::fs::create_dir_all(&env).unwrap();
    let handoff = project.join("dev.HANDOFF.md");
    std::fs::write(&handoff, b"## Goal\ncaf\xe9\n## Done this session\nx\n## Next\ny\n").unwrap();
    let c = env.to_str().unwrap();
    let start = stdout("session_start.py", &json!({"source": "startup"}), &[("CLAUDE_CONFIG_DIR", c)]);
    assert!(start.contains("Resume note") && start.contains("caf"), "{start}");
    assert!(!handoff.exists(), "the resume note was consumed");

    // The post-write check and the SessionEnd archive read it the same way.
    let out = run("handoff_check.py", &json!({"tool_input": {"file_path": handoff}}), &[]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).is_empty());

    std::fs::write(&handoff, b"## Goal\ncaf\xe9\n").unwrap();
    let db = dir.path().join("db");
    let end = stdout(
        "session_end.py",
        &json!({"session_id": "abcdef12-x", "transcript_path": "", "reason": "exit"}),
        &[("CLAUDE_CONFIG_DIR", c), ("AELLO_CONTEXTDB", db.to_str().unwrap())],
    );
    assert!(end.is_empty(), "{end}");
    let out_dir = db.join("proj").join("dev");
    let record = std::fs::read_dir(&out_dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.to_string_lossy().ends_with("_end.jsonl"))
        .expect("an _end.jsonl record");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(record).unwrap()).unwrap();
    let handoff = v["handoff"].as_str().unwrap();
    assert!(handoff.starts_with("## Goal\ncaf"), "{handoff:?}");
    assert!(handoff.contains('\u{fffd}') || handoff.contains("caf"), "{handoff:?}");
}

#[cfg(unix)]
#[test]
fn a_symlinked_handoff_is_neither_consumed_nor_checked() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("proj");
    let env = project.join(".claude-env-dev");
    std::fs::create_dir_all(&env).unwrap();
    let target = dir.path().join("real-handoff.md");
    let text = "## Goal\nx\n## Done this session\ny\n## Next\nz\n";
    std::fs::write(&target, text).unwrap();
    let handoff = project.join("dev.HANDOFF.md");
    symlink(&target, &handoff).unwrap();
    let c = env.to_str().unwrap();
    let start = stdout("session_start.py", &json!({"source": "startup"}), &[("CLAUDE_CONFIG_DIR", c)]);
    assert!(!start.contains("Resume note") && !start.contains("Handoff waiting"), "{start}");
    assert!(std::fs::symlink_metadata(&handoff).unwrap().file_type().is_symlink(), "left in place");
    assert_eq!(std::fs::read_to_string(&target).unwrap(), text);

    let out = run("handoff_check.py", &json!({"tool_input": {"file_path": handoff}}), &[]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).is_empty(), "a linked handoff is not judged");

    let db = dir.path().join("db");
    stdout(
        "session_end.py",
        &json!({"session_id": "abcdef12-x", "transcript_path": "", "reason": "exit"}),
        &[("CLAUDE_CONFIG_DIR", c), ("AELLO_CONTEXTDB", db.to_str().unwrap())],
    );
    let record = std::fs::read_dir(db.join("proj").join("dev"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.to_string_lossy().ends_with("_end.jsonl"))
        .unwrap();
    let v: Value = serde_json::from_str(&std::fs::read_to_string(record).unwrap()).unwrap();
    assert_eq!(v["handoff"], "", "a linked handoff is not archived");
    assert!(std::fs::symlink_metadata(&handoff).unwrap().file_type().is_symlink());
}
