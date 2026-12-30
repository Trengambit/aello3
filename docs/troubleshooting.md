# Troubleshooting

What a symptom means and what fixes it. Paths are in the
[reference](reference.md).

## Install and update

**`aello update` says "GitHub's anonymous rate limit is reached".** GitHub
answered 403 or 429. Without a login an address gets 60 API calls an hour,
shared by every machine behind the same NAT. Try again within the hour; no
token helps, since `aello update` sends none.

**`aello update` says "GitHub answered 404 for Trengambit/aello3".** No
release is published there. Install from source with `cargo install --git
https://github.com/Trengambit/aello3`.

**`install.sh` says "could not download SHA256SUMS — not installing" or
"SHA256SUMS has no entry for ... — not installing".** The checksum file
did not download (the network, or GitHub briefly out of reach), or it does not
list this binary. Run the line again. "checksum mismatch for ..." means a new
release became Latest between the two downloads: run the line again too. Only
a machine with neither `sha256sum` nor `shasum` installs unverified, and it
says so.

**"no prebuilt binary for ..."** Binaries are published for Linux x86_64,
macOS arm64 and x86_64, and Windows x86_64. Elsewhere, `cargo install --git
https://github.com/Trengambit/aello3`.

**`aello update` says "Already on X (latest release Y)" but you expected new
work.** It installs the latest published release, never an older one than the
running build. Uncommitted or unpushed work never reaches it. Push to main,
wait for the release, then update.

**`aello --version` is one patch behind `VERSION` after a push.** The release
workflow commits the bump back to main. `git pull --ff-only` takes it.

**Windows: "could not move the running binary aside".** Another `aello.exe`
is running, in a TUI or a session. Close it and update again. The leftover
`aello.exe.old-<pid>` is swept on the next launch.

**macOS "cannot be opened", Windows SmartScreen.** The binaries are unsigned.
`install.sh` clears the quarantine attribute; by hand it is
`xattr -d com.apple.quarantine <path>`. On Windows, "More info", then "Run
anyway".

## Login and plan

**Claude asks the env to log in although `aello login` worked.** The token is
passed as `CLAUDE_CODE_OAUTH_TOKEN` and `.claude.json` marks onboarding done,
so the wizard appears only when the env dir was created outside `aello run`
or `.claude.json` was replaced. Run `aello run <name>` again.

**"No shared login (aello login) — Claude will ask '<name>' to log in."**
There is no token in config.toml. Either run `aello login`, or let Claude log
in; the credential then lives in that env dir only.

**The header says "Claude API" and some models are missing.** The plan is not
recorded, or is `unknown`. Claude Code cannot read it from the token, so aello
tells it:

```sh
aello plan            # what is recorded
aello plan ultra      # pro | max | ultra | team | enterprise | unknown
```

It applies on each env's next launch. `aello run` asks once when a token is
set and no plan is.

**`aello login` looks hung.** It runs `claude setup-token` and echoes its
output, so the auth URL is visible on a headless box. If nothing prints at
all, run `claude setup-token` directly to see why.

## Envs and placement

**"nothing to change — pass --rename, ..."** `aello edit` was given no flag.

**"'x' collides with existing blueprint 'X'".** Names are case-insensitive
because env dirs would share one directory on Windows and macOS.

**"claude_md '<path>' is not coder, none, custom or a readable file".** The
blueprint points at a persona file that moved. Fix it with
`aello edit <name> --claude-md coder|none|custom|<path>`. `aello run` refuses
to start a silently persona-less env.

**"'<name>' moved here from <path>: its memory and sessions came along."**
Claude Code files an env's memory and sessions under the project's path, in
`.claude-env-<name>/projects/<the path, each character that is not a letter or digit a dash>/`. After
a project folder is moved, the next `aello run` there renames that folder to
the new path. It does so when a place the env has run in no longer holds it
and the new path has no folder yet; `placements.json` needs no edit. If the
env was already run at the new place (or by an aello before 0.3.38), both
folders exist: move the old one's files into the new one by hand.

**My edit to a skill disappeared.** The four skills are rewritten on every
run. Put an empty `.aello-keep` beside the `SKILL.md` you edited. If `/sync`
already mirrored the generated version, your text is in git history.

**My persona was not updated after `aello edit --claude-md`.** The persona is
written once and never overwritten by `run`. Replace it with
`aello persona <name> --from FILE`, which also marks the blueprint `custom`.

**"no env dir at ... — run `aello run <name>` ... first".** `aello restore`
adopts a mirror into an env that already exists. On a fresh clone, `aello pull`
places the env from the mirror; in an existing project, `aello run <name>` does.

**`.claude/settings.json` in the project does nothing.** Claude Code reads
settings from `CLAUDE_CONFIG_DIR`, which is the env dir. Put hooks,
permissions and env vars in `.claude-env-<name>/settings.json`.

**"warning: ... settings.json is not valid JSON — leaving it untouched".**
aello never rewrites a file it cannot parse, so its hooks stay at the old
version until the file parses again.

**A tool call was denied with "stage by explicit path", "never
force-push", "never `--no-verify`, `-n`, or setting or unsetting
`core.hooksPath` (`.githooks` aside)",
"never delete an env dir", "the env dir is rewritten on every `aello run`" or
"never open aello's config.toml".** The guard hook enforces the rules `/sync`
relies on. Do what the message says; there is no override. A blocked commit
means the pre-commit hook found key material. Deleting an env dir is
`aello remove --purge`, or you by hand outside a session. In the env dir,
memory under `projects/` and slash commands under `commands/` are the parts
to edit. An env reads and sets `config.toml` through `aello config`, which
never prints the token.

**"not placing '<name>' in your home dir".** Only a standalone blueprint may
run in home. A maintainer, contributor or local blueprint scaffolds project
files and keeps a mirror, so it belongs in a project; `cd` into one and run it
there. A standalone blueprint runs in home.

**"cannot check whether ... is committed" / a run inside a git repo fails
without git.** aello asks git which files the repo tracks so a committed
`.claude-env-<name>/` is never reconciled as yours. If git is missing or
cannot read the repo, the run stops rather than skip that check. Install git
or open the project outside the repo; a non-git project still runs without it.

**"... is committed in this repo — aello only uses env dirs it created".**
The repo carries a `.claude-env-<name>` dir; its settings and hooks would run
as yours. It is refused in a subdirectory of the repo too. If the clone
brought it, delete it: `git rm -r .claude-env-<name>`. If it is your own env,
untrack it and keep its files: `git rm -r --cached .claude-env-<name>`. Then
commit and run again.

**"... is a symlink — aello does not write through links here".** A
`<name>.HANDOFF.md` (for any role), `claude-internal/`, the mirror directory or
a link at its `memory/`, `skills/`, `commands/`, `persona.CLAUDE.md`,
`handoff.md` or `blueprint.toml`, or a scaffold path aello has to write
(`.gitignore`, `.gitattributes`, a hook in `.githooks`, `.github`,
`.github/workflows`) is a link, which could point outside the project. Mirror
links are refused before anything is read from them, on a fresh clone's first
run and by `aello restore` too. A scaffold link that already holds what aello
would write is only read, never refused, and a linked `.githooks` is left
alone: aello seeds no hooks there and says so on the env's first run. Remove
the link, then run again. When `claude-internal`
is a link because you keep mirrors elsewhere, use `aello edit <name>
--mirror-dir <git checkout>` instead, as the message says. The
same holds for a symlinked `<name>.NOTE.md` inbox, which `aello note`
refuses before it writes to any target.
Links nested *inside* the mirror's `memory/`, `skills/` or `commands/` are
skipped — never read, copied or pruned through — and do not fail the run.

**"warning: python3 is not on PATH — aello's hooks (the guard too) will not
run".** Every hook runs under Python 3.9 or newer (`python` on Windows).
Install it or put it on PATH; until then the session starts without the
banner, the rules, the guard, the handoff and the transcript archive. It also
shows when python runs but fails, as the Windows Store alias `python.exe`
does when Python is not installed ("Python was not found..."). Install
Python, or turn off the `python.exe` app execution alias.

**"failed to parse <path>: line N: ...".** `config.toml` does not parse. The
line is named but not quoted, since it may hold the token. Fix that line by
hand.

**Plan mode is denied.** By design. The response rules ask for the work or one
short question instead.

## Notes and handoff

**"<env>@<machine>: the route `ssh ...` failed (exit status: 127)".** The
other machine did not find `aello`: a command run by ssh gets sshd's `PATH`,
not the login shell's, and `~/.local/bin` is not on it. Put the full path in
the route: `aello config machines.<machine>.note "ssh <machine>
~/.local/bin/aello note {env} --from {from}"`. Status 255 is ssh itself
failing to connect.

**A note was never delivered.** `aello note` refuses unknown names and
suggests close ones, so check the sender's output first. If the target is
placed in several projects it asked for `--project`. A note lands at the
target's project root as `<Name>.NOTE.md`; the target reads and handles it in
its reply to your next prompt there, or in its first reply after boot.

**"N file(s) in `.../inbox/` hold notes taken by an earlier /note-read and not
finished."** A previous `/note-read` moved the inbox aside and did not finish.
The session finishes them in its first reply. If it did not, type `/note-read`.

**The handoff did not load.** It loads only on a fresh start, not on
`--resume` or after a compact, where the session already has its history.
Those announce "Handoff waiting" instead. Start a new session.

**The handoff check keeps complaining.** `/handoff` has a hard limit of 400
words, needs the Goal, Done this session and Next sections, and takes no
commit shas (use subjects). Move lasting facts into memory, not the note.

## Mirror and two desks

**"note: N memory note(s) in claude-internal/<name>/memory are not in this
env".** The mirror holds another desk's notes. `aello restore <name>` adopts
them, or `git rm` one to drop it. Memory is never pruned from the mirror
automatically, and it is a union across desks: a note another desk's env still
holds is mirrored again by that desk, so drop it there too.

**"Persona differs from the mirror and was kept."** `aello restore` does not
replace a persona. The printed `aello persona <name> --from
claude-internal/<name>/persona.CLAUDE.md` takes the mirror's.

**A memory note was kept and named at launch instead of taken.** Both desks
changed it since the last sync. Merge by hand, then `/sync`.

**"Kept <name>.HANDOFF.md here and mirrored it".** The mirror holds another
resume note, and its git history, on the branch checked out, never held the
one here: a branch was switched, a mirror change was discarded, or the note
was never committed. Another desk's note replaces the one here only when that
history shows it did. Nothing to do: the note here loads at the next fresh
start.

**A launch took none of the mirror's notes and listed them as "not in
this env".** The env has no hash record (`.aello-mirrored.json`): an older
aello made it, or the file was removed. Without it launch can't tell another
desk's note from one this env deleted, or a new resume note from one already
consumed. It records the mirror and takes no memory note or handoff (a skill
of your own is taken: it cannot clobber anything); a note that exists on both
sides with different text is named, and this env's copy is mirrored over the
other. The mirror's is the committed one: `git checkout` the named file in
the mirror, then `aello restore <name>`, takes it.

**`aello pull` did not create a blueprint.** It reads `blueprint.toml` from
each `claude-internal/<name>/`, written by `/sync` since 0.3.6. Run `/sync`
on the other desk once, push, pull again. Mirrors sent to a `--mirror-dir`
are not discovered.

**`/sync` stopped: the repo is public and the mirror is in it.** Memory and
personas are not for a public repo. Send the mirror to a private checkout with
`aello edit <name> --mirror-dir <path>` and sync again.

**"'<name>' keeps no mirror here".** The blueprint has a `--mirror-dir`, and
its one folder there, `<dir>/<name>/`, already holds another project's env:
the first project the blueprint ran in on this machine (a project that moves
keeps its place). Two projects in one
folder would trade memory and resume notes as if another desk had synced, so
here nothing is taken from it or written to it, `/sync` skips its mirror step,
and `aello mirror` and `aello restore` stop with the same words. Add a blueprint of its own for this project
(`aello add <other name> ...`, then `aello edit <other name> --mirror-dir
<dir>`). If the first project is gone for good, delete its env dir and this
one becomes the owner. The same happens while the first project's env dir is
missing, deleted to be recreated or on a drive that is not mounted: run the
first project again before this one, or the two mix.

**The pre-commit hook blocked a commit.** It found a provider key or token
(AWS, GitHub, Google, Stripe, Slack, Anthropic, OpenRouter or OpenAI form), a
private key, a key bundle, or a `.env`, `.env.production`, `.env.prod` or
`.env*.local` file in the staged files. Remove the secret from the
source, memory notes included. Never `--no-verify`.

**The pre-push hook blocked a push.** The remote is public and the tree
being pushed (every file, not only the change) holds a private IP, an email
address, a home path with a username, a credential assignment or a key. It
prints each `<file>:<line>:` followed by the matched text. Replace them with
placeholders, env vars or a gitignored local file and push again. Never
`--no-verify`. `aello pre-push: cannot tell whether <url> is public: gh is
not installed; tree not scanned`, or `... gh could not answer for
<owner/repo> (not logged in, offline, or not on GitHub); tree not scanned`,
means the push went through unscanned. It names the URL instead of
`<owner/repo>` for an https remote or a host that does not resolve to
github.com, which are asked about by URL only.

**`aello unarchive` says the blueprint exists after an `aello pull`.**
`aello archive` leaves the mirror where git tracks it, and `pull` creates the
blueprint again from it. `aello remove <name> --purge`, then unarchive; or
`git rm -r claude-internal/<name>` right after archiving, which archive
suggests.

## Scaffold

**Renovate is installed and nothing happens.** The seeded `renovate.json`
schedules updates before 6am UTC on Mondays and opens a Dependency Dashboard
issue first. Tick the box in that issue to run early, or wait for Monday.

**A dependency PR merged and released by itself.** The seeded `renovate.json`
lets Renovate merge the grouped minor and patch PR once its checks pass; a
major waits for you. Set `"automerge": false` in that group to merge by hand.
A `renovate.json` seeded before 0.3.30 has no automerge: add `"automerge":
true` to its minor and patch rule to get it.

**CI fails with "package.json with no committed package-lock.json".** The
seeded `ci.yml` installs from the lock on purpose. Commit one. Its Node steps
are npm's: a project with a `pnpm-lock.yaml`, `yarn.lock` or bun lockfile and
no `package-lock.json` is skipped with a notice, and a `ci.yml` seeded before
0.3.40 fails there instead. A skipped project's run passes with nothing of
the Node project tested. Add that project's own install, test and audit
steps to the file.

**CI fails with "no tests collected".** The seeded `ci.yml` runs pytest in
every Python project and treats an empty collection as the finding. Add one
test, or delete the workflow if the repo does not want CI.

**`.githooks/pre-commit` or `pre-push` changed after `aello run`.** aello
replaces its own copy when the header's `aello-pre-commit v<N>` or
`aello-pre-push v<N>` is older than the one it ships (now
`aello-pre-commit v7` and `aello-pre-push v7`), and makes its copy executable
when it is not, as after a commit from Windows. To keep your edits, delete
that header line; aello then never replaces the file.

**"note: aello's git hooks in .githooks are not active: ...".** aello sets
`core.hooksPath` only when nothing else claims the hooks. The reason names
what does: a hooks path already set, hooks of your own in `.git/hooks`, which
the setting would turn off, or files in `.githooks` aello did not write, which
it would run. The note gives `git config core.hooksPath .githooks` for when
you want aello's hooks anyway; it is printed on the run that writes or
upgrades a hook, and on an env's first run in a project, as in a fresh clone.

**"note: <dir> is inside the git repo <top>: aello seeds its git hooks and
.github/ only at a repo root".** aello ran in a subdirectory, where git does
not read `.githooks` and GitHub does not read `.github/`, so it wrote neither
(nor the Renovate note); the rest of the scaffold is still written. Run
aello from `<top>` for both; in a monorepo, ignore the note.

**CI's Rust job fails on a Cargo.lock mismatch.** Only if someone added
`--locked`. The seeded workflow does not, because the release bump commit may
leave `Cargo.lock` one behind.

## Windows

- Claude Code runs hook and `statusLine` commands through Git Bash, so Git for
  Windows (or `CLAUDE_CODE_GIT_BASH_PATH`) is required on Windows even for a
  standalone blueprint. Without it Claude Code falls back to PowerShell, which
  does not expand `$CLAUDE_CONFIG_DIR` in these shell-form hook commands, so
  every hook — the guard included — fails silently. aello
  registers them as bare commands on PATH (`python ...`, `aello statusline`),
  never as absolute paths with backslashes, and they survive `aello update`
  replacing the binary. Keep `aello` and `python` on PATH.
- `claude` is installed by npm as `claude.cmd`, which a plain process spawn
  cannot see. aello searches PATH for `claude.exe`, `.cmd` or `.bat` itself.
- Hooks read their input as UTF-8 with a BOM allowed, and `session-end.py`
  uses the `\\?\` long-path prefix, so transcripts under deep paths archive.
- The install line in the README is for `sh`; it also runs in Git Bash. In
  PowerShell use the README's `curl.exe` line: Windows PowerShell 5.1's `curl`
  is `Invoke-WebRequest`, which fails the TLS handshake with GitHub.
- `.githooks/pre-commit` has no extension, so `.gitattributes` gets
  `.githooks/* text eol=lf`; with CRLF endings `sh` would not run it.
- Testing a slash command from Git Bash: `aello run x -p "/sync"` has its
  leading slash rewritten to a Windows path. Set `MSYS_NO_PATHCONV=1` first.
- Config lives in `%APPDATA%\aello\config`, contextdb in
  `%APPDATA%\aello\contextdb`.

## Where to look

- `aello list` and `aello plan`: what config.toml holds.
- `<config dir>/placements.json`: where each blueprint has been run.
- `<config dir>/notes.jsonl`: every local inbox note delivered (a routed note
  is not logged on the sending side).
- `<contextdb>/<project>/<env>/`: every session's transcript, with an `_end.jsonl`
  record naming the reason it ended and whether the archive verified.
  `<project>` is the folder's name, not its path: two projects with the same
  folder name running the same env share one folder, in `aello search` and
  when `aello archive` moves it.
- The session's first lines, and `aello run`'s stderr: what the launch took from the mirror (`.claude-env-<name>/.aello-adopted` holds it only until the session starts and reads it).
