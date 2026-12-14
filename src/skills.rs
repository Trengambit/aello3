//! The skills aello seeds into every env, rendered per blueprint.
//!
//! Rewritten from what the transcript archive showed (Oct 2026, 73 sessions):
//! - /handoff ran a median 855 words against "tight"; it now has a hard cap and
//!   no "read first" section (persona and memory load on their own).
//! - /sync was always paired with /handoff and its failures were repo state:
//!   aello's own scaffold left uncommitted, `pull --rebase` refused on a dirty
//!   tree, a stray build artifact committed, and a secret rule narrower than the
//!   user's ("links and logins and account names are not" fine).
//! - /note overwrote unread inboxes and hit typo'd env names; appending is now
//!   done by `aello note`, which resolves the name and never truncates.
//! - Notes were read by saying "read the note left to you" far more often than
//!   by typing /note-read, so the model may run /note-read (and, since
//!   2026-10-03, /note); /sync and /handoff stay the user's.

use crate::config::Role;

/// Skills earlier versions seeded; removed unless kept.
const RETIRED: &[&str] = &["twosentences"];

/// A skill aello writes itself, now or in an earlier version.
pub fn generated(skill: &str) -> bool {
    matches!(skill, "sync" | "handoff" | "note" | "note-read") || RETIRED.contains(&skill)
}

/// (skill dir, content) — None means "should not exist" (removed unless kept).
/// `mirrors` is false where the blueprint's outside mirror is another project's.
pub fn render(name: &str, role: Role, mirror_root: Option<&str>, machine: Option<&str>, routes: &[&str], mirrors: bool) -> Vec<(&'static str, Option<String>)> {
    let mut out = vec![
        ("sync", role.git().then(|| banner("sync", sync(name, role, mirror_root, mirrors)))),
        ("handoff", Some(banner("handoff", handoff(name)))),
        ("note", Some(note(name, machine, routes))),
        ("note-read", Some(note_read(name))),
    ];
    out.extend(RETIRED.iter().map(|s| (*s, None)));
    out
}

/// `disable-model-invocation` only blocks the Skill tool. In 0.2 an agent read
/// SKILL.md and carried out /sync unasked, so the file itself says it too.
fn banner(skill: &str, body: String) -> String {
    let h1_end = body.find("\n# ").and_then(|i| body[i + 1..].find('\n').map(|j| i + 1 + j)).unwrap_or(body.len());
    let note = format!(
        "\n\n> **Only the user runs this, by typing `/{skill}`.** If you opened this file yourself, \
         stop: doing these steps *is* running it. Tell the user the skill exists instead."
    );
    format!("{}{note}{}", &body[..h1_end], &body[h1_end..])
}

/// `opus`: the skill runs on Opus at high effort. Claude Code switches for the rest of the
/// turn and returns to the session's model on the next prompt; /note stays on the session
/// model because the agent sends notes in the middle of other work.
fn frontmatter(skill: &str, description: &str, user_only: bool, opus: bool, tools: &str) -> String {
    let invocation = if user_only { "disable-model-invocation: true\n" } else { "" };
    let model = if opus { "model: opus\neffort: high\n" } else { "" };
    format!("---\nname: {skill}\ndescription: {description}\n{invocation}{model}allowed-tools: {tools}\n---\n\n")
}

fn sync(name: &str, role: Role, mirror_root: Option<&str>, mirrors: bool) -> String {
    let docs = if role.owns_docs() {
        "- `CLAUDE.md` (project root): instructions and facts for working in this codebase.\n\
         - `README.md`: what it is and why, install, a first walkthrough, every feature in a sentence.\n\
         - `CHANGELOG.md`: user-facing changes under `## [Unreleased]`, in the file's existing style.\n\
         - `docs/`: one page per topic; must match actual behaviour, not duplicate the README.\n\
         - Any other doc `CLAUDE.md` names as the maintainer's (a site, a content module, a wiki page): the same check, the same update.\n\
         First build the ground truth from the project, never from the docs or memory: run the CLI's \
         `--help` and every subcommand's `--help`; list the hook, skill and template files it ships and \
         the files it writes into a project; list the keys and screens a UI binds; list the tools it \
         shells out to. Then check both ways: every item of that list has a home in the docs, and every \
         command, flag, file, count and tool the docs name is in the list; and a new user can go from \
         install to first result from the README alone. Write what's missing, fix what's wrong, delete \
         what no longer applies. A sync that leaves a known gap is not done."
    } else {
        "- `CHANGELOG.md` only: add your user-facing changes under `## [Unreleased]`.\n\
         The project CLAUDE.md, README and docs/ belong to the maintainer env — don't edit them; \
         if they're now wrong, say so in the report."
    };
    let deploy = if role.owns_docs() {
        "\n8. **Live.** A sync is not done until what it changed is live. Read `## Deploy` in `CLAUDE.md` and \
run exactly what it says, then check what it says to check. If it says nothing is live yet: report `not live` \
and finish — that is a complete sync, not a failure. If there is no such section: look for how this \
project goes live (a deploy script, a Makefile target, `vercel.json`, a workflow that deploys on push, a \
`docker-compose.yml`, a systemd unit or ssh target in the docs). Found it: run it. Push alone deploys it: \
say so. Nothing found: ask the user once how it goes live, then write the answer as `## Deploy` in \
`CLAUDE.md` (commands, and how to check it worked) and commit that too, so the next /sync does it unasked. \
Never deploy from a branch that is not the one it serves from.\n"
    } else {
        "\n8. **Live.** This role does not deploy. If the project goes live from this branch, say in the report \
that the maintainer env needs to run /sync (or its `## Deploy` steps) for the push to reach users.\n"
    };
    let mirror = match mirror_root {
        None => format!("`claude-internal/{name}/` in this repo"),
        Some(root) => format!(
            "`{root}/{name}/`, a working tree of a separate private repo. Commit it there as its own \
             step (`git -C {root} add {name}`, commit `memory: <what changed>`, `pull --rebase`, push). \
             Never stage `claude-internal/` in this repo; if `{root}` is missing or not a git repo, stop and say so"
        ),
    };
    let mirror = if mirrors {
        format!("Run `aello mirror`. It copies this env's skills, commands, memory, persona and resume note into {mirror}.")
    } else {
        format!(
            "Skip it: `{}/{name}/` is the mirror of another project that runs `{name}`, and this one keeps none. \
             `aello mirror` here names that project. Never copy into that folder or commit in it from here.",
            mirror_root.unwrap_or_default()
        )
    };
    let stage_mirror = if mirror_root.is_none() {
        format!(", `claude-internal/{name}/` (unless `git check-ignore -q claude-internal/{name}` succeeds: then the mirror stays on disk only)")
    } else {
        String::new()
    };
    // A local role has no remote: it commits when there is a `.git` and never fetches, pulls or pushes.
    let remote = role.remote();
    let title = if remote { "memory, docs, mirror, commit, push, live" } else { "memory, docs, mirror, commit, live" };
    let done = match role {
        Role::Maintainer => {
            "commit, push and deploy. When it finishes, nothing is left behind: memory current, docs complete, \
             mirror fresh, every change committed and pushed (to a private repo you create when there is none), \
             and live where the project has a live."
        }
        Role::Contributor => {
            "commit and push. When it finishes, nothing is left behind: memory current, docs complete, mirror \
             fresh, every change committed, and pushed where the project has an `origin`."
        }
        _ => {
            "commit and deploy. When it finishes, nothing is left behind: memory current, docs complete, mirror \
             fresh, every change committed (this project has no remote: nothing is pushed), and live where the \
             project has a live."
        }
    };
    let preflight = match role {
        Role::Maintainer => {
            "Confirm this is a git repo, report the branch (warn on detached HEAD) and a short `git status`. With \
             an `origin`: `git fetch`, show ahead/behind. Without one, step 7 creates the repo, so check \
             `gh auth status` now: `gh` missing — tell the user to install it (https://cli.github.com) and stop; \
             not logged in — tell them to run `gh auth login` and stop."
        }
        Role::Contributor => {
            "Confirm this is a git repo, report the branch (warn on detached HEAD) and a short `git status`. With \
             an `origin`: `git fetch`, show ahead/behind. Without one the project is local only: never create a \
             remote (the maintainer does), and steps 5 and 7 skip their remote parts."
        }
        _ => {
            "Confirm this is a git repo, report the branch (warn on detached HEAD) and a short `git status`. No \
             remote is expected: never offer `gh repo create`. No `.git` at all: the project keeps no history — \
             say so in the report and skip steps 6 and 7."
        }
    };
    let check_scope = if remote {
        "on everything about to be staged, mirror included: `git diff` and read new files."
    } else {
        "on everything you changed, mirror included: `git diff` and read new files; without git, the files \
         you touched this session and the mirror."
    };
    let private_links = if remote {
        "links to private resources other than this repo (its own links are fine once step 5 has confirmed it is private)"
    } else {
        "links to private resources"
    };
    let visibility = if remote {
        let no_origin = if role == Role::Maintainer { " No origin yet: nothing to check, step 7 creates the repo private." } else { "" };
        format!(
            "\n   Then, with an `origin`, `gh repo view --json visibility`. If `PUBLIC` and the mirror is in this repo: \
             stop and tell the user — fix with `aello edit {name} --mirror-dir <private-repo-checkout>`.{no_origin}"
        )
    } else {
        String::new()
    };
    let stage_head = if remote {
        "**Stage by explicit path, never `git add -A` / `git add .`:**"
    } else {
        "**Stage by explicit path, never `git add -A` / `git add .`** (skip without `.git`):"
    };
    let scaffold = if remote {
        "`.gitignore`, `.gitattributes`, `.githooks/`, `.github/`, `VERSION`"
    } else {
        "`.gitignore`, `.gitattributes`, `.githooks/`"
    };
    let commit = match role {
        Role::Maintainer => format!(
            "**Commit and push.** A plain message of what changed, ending with a blank line and `Env: {name}`. Never \
             `--no-verify`: if the pre-commit hook blocks, it found key material — say what it named. With an \
             `origin`: `git pull --rebase --autostash` and `git push` (`-u origin <branch>` if there's no upstream). \
             Without one: `gh repo create <directory name> --private --source . --remote origin`, then \
             `git push -u origin <branch>` — private, always, and in this same run. Never force-push. On a rebase \
             conflict: `git rebase --abort`, stop, and report the conflicting files — never resolve one inside /sync."
        ),
        Role::Contributor => format!(
            "**Commit and push.** A plain message of what changed, ending with a blank line and `Env: {name}`. Never \
             `--no-verify`: if the pre-commit hook blocks, it found key material — say what it named. With an \
             `origin`: `git pull --rebase --autostash` and `git push` (`-u origin <branch>` if there's no upstream). \
             Without one: nothing is pulled or pushed, the project is local only. Never force-push. On a rebase \
             conflict: `git rebase --abort`, stop, and report the conflicting files — never resolve one inside /sync."
        ),
        _ => format!(
            "**Commit** (skip without `.git`). A plain message of what changed, ending with a blank line and \
             `Env: {name}`. No remote: nothing is pulled or pushed. Never `--no-verify`: if the pre-commit hook \
             blocks, it found key material — say what it named."
        ),
    };
    let report = match role {
        Role::Maintainer => "branch, commit (short sha + subject), push result (with the repo URL when step 7 created it), live result,",
        Role::Contributor => "branch, commit (short sha + subject), push result or `local only`, live result,",
        _ => "branch, commit (short sha + subject, or `no git`), push: `local only`, live result,",
    };
    let description = if remote {
        "Checkpoint the project: refresh memory and docs, mirror this env, commit, push and deploy. User runs /sync."
    } else {
        "Checkpoint the project: refresh memory and docs, mirror this env, commit locally and deploy. User runs /sync."
    };
    format!(
        "{fm}# /sync — checkpoint: {title}

Invoking this is your authorization to {done} Do only the steps below — no test runs, browser checks or CI \
polling beyond what step 8 names; if something else needs that, say so in the report.

1. **Preflight.** {preflight}

2. **Memory.** List `$CLAUDE_CONFIG_DIR/projects/` and use the directory whose name encodes this \
project's root path (never build the encoded path by hand); several candidates: name them and ask. Add what you learned this session, fix what's stale, delete what's wrong, keep the one-line \
`MEMORY.md` index in sync.

3. **Docs.** For each that exists, check it against the code and this session's changes:
{docs}

4. **Mirror.** {mirror}

5. **Sensitive-content check** {check_scope} \
Not allowed: keys, tokens, passwords, `.env` contents, logins, account names, email addresses, \
{private_links}. Fine: file paths, IPs, hostnames, domains. Grep helps (`sk-ant-`, `ghp_`, \
`AKIA`, `PRIVATE KEY`, `password`, `token`, `@`) but read each hit — a word match is not a finding. \
On a real one: stop, remove it from the source (memory note included), tell the user where it was. \
A public remote gets more: `.githooks/pre-push` refuses the push while the tree holds a private IP, an email \
address, a home path with a username, a credential assignment or a key, and prints each `file:line`; fix the \
source, never `--no-verify`.{visibility}

6. {stage_head} files you changed this session, the docs \
from step 3{stage_mirror}, and aello's own scaffold when it shows as new or modified ({scaffold}) — those \
belong in the repo, don't leave them dangling. First commit of the repo (no `HEAD` yet): the project's existing \
files too, each by path, so the repo starts complete. \
Never stage: `*.HANDOFF.md` / `*.NOTE.md` at the root, `.env*`, build output or caches (`__pycache__/`, \
`*.pyc`, `node_modules/`, `dist/`, `target/`). Check `git status` after staging.

7. {commit}
{deploy}
9. **Report** in at most 7 lines: {report} docs \
touched, memory changes, anything you found but didn't fix.
",
        fm = frontmatter("sync", description, true, true, "Bash, Read, Edit, Write, Grep, Glob"),
    )
}

fn handoff(name: &str) -> String {
    format!(
        "{fm}# /handoff — resume note for the next session

Write `{name}.HANDOFF.md` at the project root (exactly that name). The next session of `{name}` gets it \
injected at boot and the file is deleted, so it must stand alone: the reader has none of this conversation. \
Persona and memory load on their own — don't point at them.

**Hard limit: 400 words.** Facts worth keeping beyond the next session go into memory, not here.

```
# Handoff — {name} — <YYYY-MM-DD HH:MM UTC>

## Goal
<one or two lines: what we're ultimately trying to achieve>

## Done this session
- <change> — <file or commit subject>   (subjects, not shas: /sync rebases and shas change)
<one line on git state: committed and pushed, committed only, or uncommitted files by name>

## Next
1. <the concrete next action, specific enough to start without re-deriving it>
2. ...

## Waiting on the user
- <decision or action only they can take, with the options> (omit if none)

## Gotchas
- <traps: failing tests, environment quirks, decisions made and why> (omit if none)
```

Point at other envs' notes and long outputs by path; don't copy them in. Never put credentials in it. \
Then reply in one line with the path. Where this env has a `/sync` and the user runs it next, this note rides along to the mirror.
",
        fm = frontmatter(
            "handoff",
            &format!("Write {name}.HANDOFF.md, a self-contained resume note for the next session. User runs /handoff."),
            true,
            true,
            "Write, Read, Bash",
        ),
    )
}

fn note(name: &str, machine: Option<&str>, routes: &[&str]) -> String {
    let reach = match (machine, routes) {
        (None, _) => "This machine has no `machine` in config.toml, so `aello note` refuses to route; tell the user \
to set it with `aello config machine <name>`."
            .to_string(),
        (Some(_), []) => "No machine has a route from here yet: tell the user to add one with `aello config \
machines.<name>.note \"<command using {env} and {from}>\"`, and say the note could not leave this machine."
            .to_string(),
        (Some(_), r) => format!("Machines with a route from here: {}.", r.join(", ")),
    };
    format!(
        "{fm}# /note — message another environment

Both the user and you run this. The user types `/note <Env> [brief]` (`/note SysAdmin ask about the \
backup cron`). You run it yourself whenever another env needs to act on or know something from this \
session: send the note, don't list it as a step for the user. No env name known: ask which env, and stop.

1. Write the note from what this session knows. Under 300 words. Shape it:
   - **Action needed:** yes / no (FYI) — first line.
   - **Context:** one or two lines, enough for an env with none of this conversation.
   - **Asks:** numbered, each answerable on its own; name files and paths.
   Never include credentials.
2. Send it with `aello note`, which resolves each name to its env (any repo), appends under a \
`## from {name} — <time>` heading, and never overwrites what's waiting:
   ```sh
   aello note <Env> [<Env> ...] <<'EOF'
   <note>
   EOF
   ```
   Never write or edit a `*.NOTE.md` file yourself. If `aello note` rejects a name, show the user the \
candidates it lists and stop — don't guess.
   An env on another machine — the user names it (`/note SysAdmin@laptop-main`, `... on vps`) or the \
project's CLAUDE.md puts it there — is `<Env>@<machine>`: `aello note SysAdmin@laptop-main` sends along \
that machine's route in config.toml and signs it `{name}@<this machine>`. A bare name stays on this \
machine. {reach}
3. Reply with one line per delivered note: env, full path (or the machine it was routed to), and what it asks. When you sent it \
unasked, add a step for the user to start that env and type `/note-read` there.
",
        fm = frontmatter(
            "note",
            "Leave a note in another aello environment's inbox. Use whenever another env needs to act on or know something from this session, instead of asking the user to send it; the user can also run /note <env> [brief].",
            false,
            false,
            "Bash, Read",
        ),
    )
}

fn note_read(name: &str) -> String {
    format!(
        "{fm}# /note-read — read and act on your inbox

Other envs leave notes for `{name}` in `{name}.NOTE.md` at the project root, each under a \
`## from <env> — <time>` heading; `<env>@<machine>` is an env on another machine, answered with \
`aello note <env>@<machine>`.

1. Take the inbox before reading it, so a note arriving meanwhile starts a fresh file instead of being \
lost: run `aello note --take`. It moves `{name}.NOTE.md` into `$CLAUDE_CONFIG_DIR/inbox/<time>.md` and \
prints that path. If it prints `inbox empty` and `$CLAUDE_CONFIG_DIR/inbox/` holds no files, say the \
inbox is empty and stop.
2. Read the moved copy in full, plus any older file already in `$CLAUDE_CONFIG_DIR/inbox/`: those are \
notes taken by an earlier /note-read and still open. List each note in one line: sender, action needed \
or FYI, the ask.
3. Act on the notes oldest first. A note needing a user decision becomes a step for the user, with your \
recommendation. Where a sender needs an answer, send it yourself with the note skill and name that env \
in your reply.
4. Delete the moved copy only when every note is handled. Otherwise leave it (in the gitignored env dir) \
and say which are still open.
5. Never delete `{name}.NOTE.md` at the root if it reappears: those notes arrived after step 1.
",
        fm = frontmatter(
            "note-read",
            "Read and act on the notes other aello environments left for this one. Use when the user says /note-read, \"read the note(s) left to you\", \"check your notes\" or similar.",
            false,
            true,
            "Bash, Read",
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(name: &str, role: Role, skill: &str) -> Option<String> {
        render(name, role, None, None, &[], true).into_iter().find(|(s, _)| *s == skill).unwrap().1
    }

    #[test]
    fn sync_follows_the_role() {
        assert!(get("dev", Role::Standalone, "sync").is_none());
        let m = get("dev", Role::Maintainer, "sync").unwrap();
        assert!(m.contains("README.md") && m.contains("Env: dev") && m.contains("claude-internal/dev/"));
        assert!(m.contains("Read `## Deploy` in `CLAUDE.md`") && m.contains("report `not live`"));
        assert!(m.contains("gh repo create <directory name> --private") && m.contains("gh auth status"));
        assert!(m.contains("Any other doc `CLAUDE.md` names as the maintainer's"));
        let c = get("dev", Role::Contributor, "sync").unwrap();
        assert!(c.contains("CHANGELOG.md` only") && !c.contains("README.md`: what") && !c.contains("names as the maintainer's"));
        assert!(c.contains("This role does not deploy") && !c.contains("Read `## Deploy`"));
        assert!(c.contains("never create a remote") && !c.contains("gh repo create") && c.contains("`local only`"));
        let l = get("dev", Role::Local, "sync").unwrap();
        assert!(l.contains("README.md`: what") && l.contains("Env: dev") && l.contains("Read `## Deploy`"));
        assert!(l.contains("push: `local only`") && l.contains("skip without `.git`"));
        assert!(!l.contains("git push") && !l.contains("gh repo view") && !l.contains("`VERSION`"));
    }

    #[test]
    fn note_lists_the_routed_machines() {
        let note = |m, r: &[&str]| render("dev", Role::Standalone, None, m, r, true).into_iter().find(|(s, _)| *s == "note").unwrap().1.unwrap();
        let n = note(Some("vps"), &["laptop-main", "nas"]);
        assert!(n.contains("Machines with a route from here: laptop-main, nas.") && n.contains("`dev@<this machine>`"), "{n}");
        assert!(note(Some("vps"), &[]).contains("`aello config machines.<name>.note \"<command using {env} and {from}>\"`"));
        assert!(note(None, &["nas"]).contains("`aello config machine <name>`"));
    }

    #[test]
    fn a_gitignored_mirror_is_not_staged() {
        let s = get("dev", Role::Maintainer, "sync").unwrap();
        assert!(s.contains("`claude-internal/dev/` (unless `git check-ignore -q claude-internal/dev` succeeds"), "{s}");
    }

    #[test]
    fn external_mirror_is_never_staged_here() {
        let s = render("TD", Role::Maintainer, Some("~/priv"), None, &[], true).remove(0).1.unwrap();
        assert!(s.contains("`~/priv/TD/`") && s.contains("Never stage `claude-internal/`"));
    }

    #[test]
    fn only_sync_and_handoff_are_user_only() {
        for (skill, body) in render("dev", Role::Maintainer, None, None, &[], true) {
            let Some(body) = body else { continue };
            assert!(body.starts_with(&format!("---\nname: {skill}\n")));
            let user_only = skill == "sync" || skill == "handoff";
            assert_eq!(body.contains("disable-model-invocation: true"), user_only, "{skill}");
            assert_eq!(body.contains("\nmodel: opus\neffort: high\n"), skill != "note", "{skill}");
            // Both halves: the flag, and the banner straight under the H1.
            let after_h1 = body.split_once("\n# ").unwrap().1.split_once('\n').unwrap().1;
            let needle = format!("\n> **Only the user runs this, by typing `/{skill}`.**");
            assert_eq!(after_h1.starts_with(&needle), user_only, "{skill}: {after_h1:.80}");
        }
    }

    #[test]
    fn twosentences_is_retired() {
        assert!(get("dev", Role::Maintainer, "twosentences").is_none());
    }
}
