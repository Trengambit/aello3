# Changelog

## [Unreleased]

## [0.3.45] — 2026-12-30

- Docs: corrected what aello's own CI runs. `ci.yml` runs `cargo test` on Linux
  and Windows plus `cargo clippy --all-targets -- -D warnings` and `cargo
  audit` on Linux; the release workflow's gate runs only `cargo test`. README,
  CONTRIBUTING and SECURITY said there was no lint/audit job. Also qualified the
  README quick start's `git init` advice for roles that do not sync.

## [0.3.44] — 2026-12-30

- Blueprint effort now reaches Claude: `aello run` passes `--effort <level>` and
  still writes `effortLevel` for older Claude Code. Current Claude Code ignores
  `effortLevel` in user settings for its current models and rejects `max`
  there, so the blueprint's effort was silently ineffective.
- A headless run passed through as `-- -p`/`--print` skips the plan question
  and the update notice too, matching `AELLO_HEADLESS=1` and the docs.
- `install.sh` runs on stock macOS: both temp files use portable `mktemp`
  templates, with `TMPDIR` honoured.
- Windows: Git for Windows (Git Bash) is documented as a requirement for the
  hooks and status line; without it Claude Code's PowerShell fallback makes
  every hook fail silently.
- Guard: resolves the real config directory (`AELLO_CONFIG_DIR` or the platform
  default, including Grep on a parent of it), so an override protects its
  `config.toml` and a checkout named `aello` is no longer denied. It allows
  `git -c core.hooksPath=.githooks`, and catches `git.exe`, `git add ./` or
  `:/`, and `--work-tree <dir>`.
- `placements.json` updates take an advisory lock and merge from a fresh read,
  so parallel `aello run`s and `pull`s keep every placement.
- Notes: a session that has `cd`'d into a subdirectory still sends to its own
  project; a failed local target names what was already delivered.
- Search: strings nested in a tool call's input (arrays and objects, such as an
  `old_string` holding a Windows path) are found as written.
- Archive and unarchive: restoring into another standing project keeps that
  project's origin mirror and memory instead of adopting them; both check a
  blocked mirror before moving env/; `aello archive` listing survives a closed
  pipe.
- `remove --purge` deletes the env and in-project mirror before removing the
  blueprint, so a failed delete can be retried.
- `aello edit --rename` with `--mirror-dir` moves the old mirror and updates
  each moved env's `.aello.toml`; changing only `--mirror-dir` moves it too. A
  rename refuses before config changes when a root note would collide or
  `claude-internal` is a link.
- `aello init` checks for blueprints before login, and a cancelled login saves
  no blueprint. `run --resume <name>` matches the blueprint name
  case-insensitively. `restore` requires an existing env, `aello mirror` refuses
  a standalone env, and `aello config plan ""` says how to unset it.
- Mirrors: a no-state launch adopts mirror-only user or `.aello-keep` skills
  instead of pruning them; a no-record `/sync` keeps a pulled resume note; links
  at the mirror directory (external roots included) or at a resume note are
  refused, while a link nested in `memory/`, `skills/` or `commands/` is
  skipped; a committed-env check fails closed when git cannot answer; a
  case-only skill name is not pruned.
- Hooks: SessionStart records notes as announced so the first prompt does not
  repeat them; a heading-less or empty NOTE.md is not a note; the handoff check
  and archive accept non-UTF-8 with replacement.
- TUI: `A` archives this project's placement, so a blueprint placed in several
  projects is no longer a dead end; docs scrolling stops at the end; the add
  form's defaults are documented.
- Docs and site corrected against the code: `--claude-md` never replaces an
  existing persona; a fresh env takes the mirror's persona; `AELLO_CONTEXTDB` is
  not a setting; the reference has an environment-variable table and the
  `list --json` shape; `run --resume <name>`, local-only `notes.jsonl`,
  `init`'s login order and fixed effort, the site's config.toml keys, Git Bash,
  on-demand env files, command counts, symlink scope, mirror moves, contributor
  sync wording and nested search are stated as the code behaves.

## [0.3.43] — 2026-12-30

- README: a new front door — logo, badges, real TUI and CLI captures, the
  six-stop loop diagram, a day with two envs end to end, the four roles, the
  mirror and another desk, requirements and install, the trust boundary,
  development, and how a release is delivered.
- Community files: CONTRIBUTING, SECURITY, CODE_OF_CONDUCT, bug-report and
  feature-request forms and a pull-request template; GitHub private
  vulnerability reporting is enabled.
- Docs: `/handoff` is consumed by the next fresh interactive session (a resume,
  compact or headless run keeps it); only local inbox deliveries are logged in
  `notes.jsonl`; a symlinked resume note is refused for a role that keeps a
  mirror; the run synopsis names `--prompt` beside `-p`.
- Site: the feature site is rebuilt as a working drawing of one repo —
  aello.8thfloorhq.com, source in Trengambit/aello-site — and follows the
  released version.

## [0.3.42] — 2026-12-15

- `aello run --prompt` is named beside `-p` in the run synopsis
  (`docs/reference.md`).

## [0.3.41] — 2026-12-14

- A resume note is no longer replaced or removed after a branch switch. 0.3.40
  read every change in the mirror as another desk's: switching to a branch
  whose mirror held an older note delivered that one in place of the note
  here, a branch with none deleted it as "consumed", and so did discarding an
  uncommitted mirror change. Now the mirror's git history, on the branch
  checked out, must have held this desk's note and moved on; otherwise the
  note here is kept, mirrored and named.
- `aello unarchive` into another project no longer hands it the memory and
  sessions of the project the env left. 0.3.40 did whenever that project held
  no env dir, which is always so after an archive. They follow only when the
  folder it left is gone, at unarchive time, and the old path is not recorded
  as a place the env runs in. The archived mirror copy is dropped when the
  mirror is already there (an outside one, or one a moved project took
  along), so nothing is left behind to refuse the next `aello archive`.
- Git hooks v7, replacing aello's own older copies on the next run:
  - pre-push catches a private IP after an `@` again (`ssh ubuntu@...`, a
    database URL) and an address at a numeric host. v6 took them for package
    versions. An image name or a package file is now the whole match, ending
    in a file type.
  - pre-push passes the numbered and dashed generic names again
    (`/home/user1`, `/home/user-name`) and the Windows runner's account. v6
    blocked them.
  - the private-key-in-JSON check, in both hooks, needs a full line of key
    material: a placeholder or a shortened example in a doc passes, which v6
    blocked at commit. A key from a CRLF file, or escaped twice inside another
    JSON string, is caught.
- A headless run leaves the launch's report of what came from the mirror for
  the next interactive start, as it leaves the resume note. It consumed the
  report and told the one-shot session a note was delivered to it.
  `aello run <name> -- -p ...`, claude's own flag, counts as headless too.
- `aello edit --rename` no longer names the projects it just renamed as ones
  it "could not reach". It again refuses a name whose outside mirror belongs
  to another blueprint when this one never ran on this machine.
- A launch with no record of its last sync names a differing resume note too.
  A report that took nothing no longer opens with "Taken from".
- The guard judges a Write or Edit path after `..` is resolved:
  `skills/mine/../../settings.json` is settings.json. aello's four skills are
  refused in any case, and a file directly in `skills/`.
- The seeded `ci.yml` finds another manager's lockfile at the repo root too (a
  workspace), and a skipped Node project no longer ends with "no Python, Node
  or Rust manifest found". The notice says the run tests nothing of it.
- The Python warning names the version it found, says that none of the hooks
  run before 3.6, and reads past a line a wrapper prints first. Such a
  wrapper was reported as "older than 3.9".
- The TUI's add and edit form is as tall as its wrapped text: a long persona
  path no longer pushes the error off the bottom.
- `aello config <unknown key> ""` says there is no such key.
  `aello config --unset machines.<m>.note` says the machine was removed.
- `aello restore` in a moved project prints the "several earlier places" note
  once. The note about a `placements.json` that cannot be read says what that
  turns off.
- README: the status of the release, and where bugs go.

## [0.3.40] — 2026-12-14

- `/sync` takes what a pull brought before it writes. In a session left open,
  the pull at the end of one `/sync` brings the other desk's notes into the
  mirror, and the next `/sync` wrote this env's older copies back over them,
  pruned that desk's own skills, and recorded its new notes as already seen,
  so no launch took them. `aello mirror` now adopts first, as a launch does.
- The resume note survives the round trip between two desks. A note written
  on one desk and consumed on the other was delivered again on the first, and
  when the other desk had left its own note, the first desk kept its stale one
  and mirrored it over. The root note is now decided against what this desk
  last mirrored: gone when the mirror dropped it, replaced when the mirror
  holds another, kept when it was written after the last sync.
- A headless `aello run <name> -p ...` no longer consumes the resume note: it
  waits for the next interactive start.
- Git hooks v6, replacing aello's own older copies on the next run:
  - pre-push no longer blocks the accounts stock containers and CI images run
    as (`/home/node`, `/home/vscode`, `/home/ubuntu` and the like), image
    names such as `logo@2x.png`, or package versions such as `name@1.2.3.tgz`.
    The generic names are matched whole: a real account whose name began
    with `user` passed as `/home/user`.
  - both hooks see a private key inside a JSON string, as a service-account
    file holds it.
- The guard refuses `git clean -x` and `-X`: the env dir, unread notes and the
  resume note are gitignored, and it deleted them. It lets Claude write a
  skill of your own under the env's `skills/`.
- `aello prune` and `aello search` read only the three kinds of file the
  SessionEnd hook writes, in real folders. With `contextdb` set to a shared
  folder, prune deleted any file there named like a timestamp, and it
  followed a linked folder out of the archive.
- `aello config <key> ""` is refused; `aello config machine ""` made routed
  notes sign as `<env>@`. `aello config --unset machines.<m>.note`, the key
  the help names, removes the machine instead of failing.
- `aello run` warns when `python3` is older than 3.9, which three hooks need.
  It only checked that one runs.
- The TUI's add and edit form shows every field on an 80x24 terminal. It hid
  the Effort field and every error there. `L` says when a login was cancelled
  instead of `Login saved.`
- `aello unarchive` into a project that moved while archived brings the env's
  memory and sessions to the new path on the next run. An archived mirror copy
  is dropped only when the env returns to the project it left.
- `aello restore` in a moved project that owns an outside mirror follows the
  move before it asks who the owner is. `aello edit --rename` names a
  registered project it could not reach, and accepts an outside mirror that
  another desk's rename already moved.
- A launch with no record of its last sync names each note that differs from
  the mirror, with the way to take the mirror's. It mirrored this env's copy
  over the other without a word.
- A `placements.json` that does not parse is left as it is, with a note. It
  was replaced by one holding a single entry.
- The seeded `ci.yml` skips a pnpm, yarn or bun project with a notice. It
  failed every push there, saying no lockfile was committed.
- Docs corrected against the code: memory and your own skills are a union
  across desks, so a deletion takes deleting on each; pull before working on
  another desk; `aello restore` replaces the resume note; a config save drops
  comments and unknown keys; the session archive's file names carry the first
  8 characters of the session id; everything pre-commit refuses is listed; the
  pre-push hook's limits are stated; `aello edit --help` describes `--model`
  and `--claude-md`; the Renovate note comes with the run that seeds its
  config.

## [0.3.39] — 2026-12-14

- A release's page on GitHub lists that version's CHANGELOG entries. It carried
  only the version and the build's commit.
- Docs corrected against the code: the `--claude-md` synopsis and help list
  `custom`; `aello note --take` takes `--project`; the list of commands that
  write config.toml is complete; a seeded `.gitattributes` starting with `*
  text=auto` is documented; an archived `blueprint.toml` comes back as it is
  (only a hand-made archive's `mirror/blueprint.toml` maps a persona path to
  `custom`); a settings.json BOM goes the next time aello changes the file;
  `.aello-adopted` is gone once the session starts; the encoded project path
  replaces each character that is not a letter or digit; a hook script named
  like a retired 0.2 one is removed; same-named project folders share one
  transcript folder; the installer verifies only where `sha256sum` or `shasum`
  exists.
- `aello run --resume <name>` runs that blueprint and resumes its latest
  session. The name was read as a session id, and with several blueprints the
  error said no name was given. A real session id after the name works as
  before.
- `aello config contextdb <path>` stores the path absolute and refuses an empty
  one. A relative path was read against each session's working directory, so
  transcripts were archived into every project's own tree and `aello search`
  found them only from there.
- `aello login` exits 0 when the plan question gets no answer because stdin has
  ended: the login was already saved. It says `Plan not set. Set it with: aello
  plan <plan>`.
- `aello pull` names the mirror whose `blueprint.toml` it cannot take
  (`claude-internal/<name>/blueprint.toml`) instead of stopping with a bare
  `unknown model`.
- settings.json: aello sets only `type` and `command` on its status line. It
  replaced the whole object on every run, which dropped a key of yours such as
  `padding`.
- `aello archive --project <dir>` names the env dirs the blueprint leaves in
  its other projects (`Left <dir> (delete it by hand)`), as `aello remove`
  does. It dropped the blueprint and its registry entry without a word about
  them.
- `aello note` to several targets says what already arrived when a route fails
  or cannot be started: local inboxes are written first and routes go one by
  one, so sending the same command again delivered those notes twice. The
  error now ends with `already delivered to <names>: send again without them`.
- The guard also stops the other everyday spellings of two things it already
  refused: deleting an env dir with `rm -R`, `rm -Rf`, `rm -f -r` or `rm
  --recursive`, and staging everything with `-A` or `-u` inside a flag cluster.
  `git rm --cached -r` on an env dir stays allowed in either flag order.
- `aello restore` in a moved project follows the move first. It created the new
  path's folder, so the next run found nothing to take and the old path's
  sessions stayed behind without a word.
- An env dir recreated from the mirror keeps a resume note already at the
  project root: `/handoff` writes it after the last launch mirrored the older
  one, which replaced it.
- A project copied together with its env dir, or moved in a way that left two
  candidate folders, starts from the mirror's memory. It started from the two
  seed notes, and the same launch wrote that seed index over the tracked
  mirror's `MEMORY.md`.
- A standalone blueprint removes only a mirror its own env wrote under an
  earlier git role. A same-named mirror that a clone carries is another desk's:
  `aello run` and `aello pull` deleted it from the working tree.
- A skill of your own that another desk synced is adopted at launch, like a
  memory note. Only skills marked `.aello-keep` were adopted, so the launch
  pruned the other desk's skill from the tracked mirror instead, and the two
  desks undid each other on every sync. The four generated skills are still
  each env's own to write. Your own skills are now a union across desks, so
  deleting one takes deleting it on every desk.
- The TUI's `u` (and `aello update`) installs to the binary's path when another
  window has already replaced it. On Linux the running binary's path then reads
  `<path> (deleted)`, and the new build was written to a stray file of that
  name beside the real one.
- `aello search` skips a transcript it cannot open and names it on stderr. One
  unreadable file made the whole search fail and show none of the hits in the
  others.
- `aello config --unset blueprints` is refused. It deleted every blueprint in
  one word, while `aello remove` asks before dropping one; setting
  `blueprints.<key>` was already refused.
- A headless `aello run <name> -p ...` no longer asks which plan the login is
  on. With a token set, no plan recorded and a terminal on stdin, the question
  was printed to stdout, into the output a `-p` run promises is Claude's only,
  and the run waited for an answer nobody saw. The next interactive run asks.
- Docs: the ssh note route is written with the other machine's full path,
  `ssh vps ~/.local/bin/aello note {env} --from {from}`. The bare `aello` the
  guide and reference showed is not found on a stock Ubuntu or Debian, where a
  command run by ssh does not get `~/.local/bin` on its `PATH`; the route then
  failed with exit status 127. Troubleshooting has the entry.

- The seeded `version.yml` also runs on `master`. A stock `git init` still
  names the first branch master, and the workflow fired on main only, so a
  new project following the guide never got a version bump. It now triggers
  on both and pushes back to the branch that was pushed; a manual run bumps
  the default branch. A project that already has the file keeps its own: add
  `master` to `branches:` there by hand.

- Git hooks v5, replacing aello's own older copies on the next run:
  - pre-push no longer blocks ordinary Python on a public repo. A name on the
    right of a credential word (`self.password = password`, `token =
    new_token`, `token: SecretStr`, `secret = secrets[0]`, `token =
    headers["Authorization"]`) counted as a password, because no `;` ends the
    line. An unquoted value of letters and underscores only is now read as a
    name after `:` or after an `=` with a space beside it, and so is an
    indexed name. So `password: hunterhunter` needs a digit or a sign to be
    seen. The same value in an env file's `PASSWORD=` line, a quoted value and
    anything that starts like a provider key count as before.
  - both hooks know OpenAI keys (`sk-proj-…`, `sk-svcacct-…`, `sk-admin-…`
    and the older `sk-…` of letters and digits).
  - pre-commit also refuses `.env.<anything>.local`; `.env.development` and
    the like, often checked in on purpose, still pass.
  - pre-commit looks at each staged file once before its detailed checks: a
    first commit of a large project took minutes. Measured on one loaded
    machine with 600 staged files: 70 s before, 9 s now.

- A blueprint with `--mirror-dir` run in two projects no longer mixes them. Its
  mirror is one folder, `<dir>/<name>/`, so the second project was seeded with
  the first one's memory and resume note, and each later launch traded notes
  between the two as if another desk had synced. The mirror is now the first
  project's, and stays its own when that project moves: any other project
  runs without one and says so, its `/sync` skips the mirror step, and `aello
  mirror` and `aello restore` refuse there. Give each project a blueprint of
  its own.

## [0.3.38] — 2026-12-12

- A project folder that was moved keeps its env's memory and sessions: Claude
  Code files them under the project's path, so the first `aello run` at the
  new place started with seeded memory and no sessions to resume. That run now
  renames the old path's folder to the new one and says so. A copy of a
  project, or a path that already has a folder, is left as it is.

## [0.3.37] — 2026-12-12

- README: an existing install is upgraded with `aello update`, which replaces
  the binary where it is; the install lines would add a second copy.

## [0.3.36] — 2026-12-09

- The first public version, from https://github.com/Trengambit/aello3, with
  its site at https://aello.8thfloorhq.com. The licences name Trengambit.
- install.sh needs only curl: it downloads from the release marked Latest, no
  `gh` or login, and refuses to install when `SHA256SUMS` cannot be downloaded
  or does not list the binary. The README's install lines, Windows included,
  are plain downloads.
- `aello update` and the daily newer-release check are anonymous, so a stale
  `GH_TOKEN` or `gh` login no longer breaks them; a 403 or 429 is reported as
  GitHub's rate limit, and the downloads come from `browser_download_url`,
  outside that limit. `aello update` (and the TUI's `u`) never installs a
  release older than the running build, and removes its partial staging file
  when writing the new binary fails.
- The Linux binary is a static musl build, so it runs on glibc older than
  2.34; the Windows binary links the C runtime statically and starts without
  the VC++ redistributable.
- Releases run one at a time; a rerun for the same version heads the
  CHANGELOG once and tags the commit it built. The rolling `latest` release is
  gone. Pull requests run the tests on Windows too. serde_json, url and cookie
  are updated past their advisories; `cargo audit` passes again.
- A cloned repo can no longer make aello read, write or delete outside the
  project. aello refuses a symlinked `<name>.HANDOFF.md` or `<name>.NOTE.md`
  (`aello note` before it writes to any target), any symlink in a mirror
  (`claude-internal/`, the mirror dir, its `memory/`, `skills/`, `commands/`,
  `persona.CLAUDE.md`, `handoff.md` or `blueprint.toml`), and a symlinked
  `.gitignore`, `.gitattributes`, `.githooks/pre-commit` or `pre-push`,
  `.github` or `.github/workflows` it would have to write, instead of writing
  or pruning through it. A linked `.githooks` gets no hooks, and the env's
  first run says so. Behind a linked `claude-internal`, a standalone run and
  `aello remove --purge` leave the mirror alone. Mirror links are refused before anything is read from them, so
  a fresh clone's link no longer copies an outside file into the env and from
  there into the tracked mirror. A symlinked `claude-internal` names `aello
  edit <name> --mirror-dir` for keeping mirrors outside the project.
- In a git repo or any subdirectory of one, aello refuses an env dir the repo
  has committed. Its settings, hooks and MCP servers would otherwise run as
  the user's own. The error gives `git rm -r .claude-env-<name>` for one the
  clone brought and `git rm -r --cached .claude-env-<name>` for your own env,
  which keeps its files.
- `aello run` no longer turns off a project's own git hooks. It sets
  `core.hooksPath` to `.githooks` only when no hooks path is set in any scope,
  `.git/hooks` holds nothing but samples, and `.githooks` holds only aello's
  own hooks. Otherwise it leaves the setting alone and, on the run that writes
  the hooks and on an env's first run in a project (a fresh clone, say), says
  why and gives the command that turns them on. Before, a pre-commit-framework
  or hand-written hook in `.git/hooks` stopped running without a word, and
  hooks a cloned repo shipped in `.githooks` (a `post-checkout`, say) started
  running.
- aello makes its own `.githooks/pre-commit` and `pre-push` executable when
  they are not, as when they were committed from Windows. Before, git skipped
  them with only a hint.
- The pre-commit hook (`aello-pre-commit v4`) scans renamed files and staged
  paths that contain a space. Before, a key in `my keys.txt`, or one appended
  to a file moved with `git mv`, was committed.
- Both git hooks catch real Anthropic keys and OAuth tokens, which are
  mixed-case (`sk-ant-oat01-…`), and fine-grained GitHub tokens
  (`github_pat_…`). Before, nearly all of them passed.
- The pre-push hook (`aello-pre-push v4`) checks a remote reached through an
  ssh host alias (`git@github-work:owner/repo.git`) by its owner/repo when
  `ssh -G` resolves that host to github.com or ssh.github.com; an https remote or another host
  is asked about by its URL only. Before, it could not tell such a remote's
  visibility and let the push through unscanned. When it does skip the scan,
  it now says why: gh is not installed, or gh could not answer for that repo.
- The pre-push hook no longer reports ordinary code such as `let token =
  cfg.oauth_token.clone();`, `pub token: Option<&str>`, `token: string |
  null;`, `git@github.com:` remotes or `@….local` addresses. It now catches `DB_PASSWORD=…` and
  `GITHUB_TOKEN=…` in capitals, and a key in `examples/` or on a line that
  also says 'example'. It reports `file:line:` and the matched text.
- Run in a subdirectory of a git repo, a maintainer or contributor no longer
  gets `.github/` or the Renovate note, since GitHub reads `.github/` only at
  the root; the run that scaffolds it says that the git hooks and `.github/`
  are seeded only at the repo root, and names the root. A project that is not
  yet a git repo still gets them.
- `aello run` refuses to scaffold your home dir: a maintainer, contributor or
  local blueprint not yet placed there says to cd into a project; a standalone
  one still runs.
- `aello run` warns when python3 (`python` on Windows) is missing or runs and
  fails, as the Windows Store alias does when Python is not installed, since
  every hook, the guard included, needs it. `aello run -p` keeps the no-login
  notice and the list of what it took from the mirror out of stdout, so
  stdout carries only Claude's output.
- guard: the git rules read past git's global options (`-C <dir>`, `-c
  <key=value>`, `--no-pager`), and also deny `git commit -n`, setting or unsetting
  `core.hooksPath` in any letter case, a clustered `-uf` and a `+ref` force
  push. Reading the hooks path and `git config core.hooksPath .githooks`, the
  activation aello's note gives, pass. The git, NOTE.md and env-dir rules
  apply to the PowerShell tool too, not only to Bash: `Remove-Item -Recurse`
  of an env dir, and `Remove-Item`, `Move-Item`, `Set-Content`, `Add-Content`
  or `Out-File` on a `*.NOTE.md`, are refused. `git rm -r --cached` of an env
  dir, which deletes nothing, is no longer denied.
- guard: writing the env's `commands/` (your slash commands) is allowed, as the
  docs say, and a quoted commit message that names a rule (`-m "never use
  --no-verify"`, `-sm` too, escaped quotes included) is no longer denied.
- Only a hook that runs `$CLAUDE_CONFIG_DIR/hooks/<script>` counts as aello's.
  A user's own `guard.py` or `my-attention.py` hook keeps its matcher, and
  aello's guard is installed beside it.
- A `settings.json` with a UTF-8 BOM is now read and maintained, not left
  alone as invalid JSON.
- The SessionEnd hook asks Claude Code for up to 60 s, so a long session is
  archived before exit instead of being cut off at 1.5 s.
- SessionStart: a resume note that is not UTF-8 is delivered instead of being
  left behind as a `.taken-<pid>` file. handoff-check: `ed25519` is no longer
  mistaken for a commit sha.
- The seeded working-style and review-style memory notes give their reasons
  as aello's defaults, not as one user's dated history. An unedited
  working-style or review-style note is updated.
- A persona path and `--mirror-dir` are stored absolute, with `~` expanded, so
  they name the same file from every project; on Linux and macOS with `..` and
  the symlinks in their dir resolved, so they keep working after the dir they were typed in is
  moved or deleted. A relative `--project` given to `pull`, `restore`,
  `persona`, `archive`, `unarchive` or `note` is made absolute, so
  `edit --rename` finds that env, and the transcript archive, `ORIGIN` and
  `placements.json` hold the full path.
- A config.toml parse error names the line but no longer quotes it, so a
  hand-broken token line stays out of the output. Two aello commands saving
  config.toml at once no longer fail with a bare 'No such file or directory'.
- `aello login` reads a token printed in ANSI colour, and refuses a pasted line
  that is not an sk-ant- token instead of saving it.
- A new blueprint name cannot start with '-'; one an older version allowed
  can still be removed (`aello remove --yes -- -x`) and renamed. A name typed
  in the wrong case gets a 'did you mean' hint.
- `edit --help` says `--rename` moves every project; `--rename` refuses a name
  whose `--mirror-dir` mirror already exists. `aello remove` names the env
  dirs it leaves in other projects, to be deleted by hand.
- `aello persona --from` says a project the blueprint has not run in yet
  starts with no persona.
- `aello pull` works in a repo whose branch has no upstream, stops with git's
  error in a repo git cannot read (a broken `.git` file, 'dubious
  ownership'), skips plain files such as `.DS_Store` in `claude-internal/`
  instead of failing on them, and never reads a mirrored blueprint.toml's
  persona path as a file: it becomes `custom`.
- A launch no longer rewrites the mirror's `blueprint.toml` from this desk's
  config. Only /sync does, so two desks that disagree keep a clean tree and
  `aello pull` works.
- A standalone blueprint no longer seeds itself from a same-named mirror. It
  now says when it removes one.
- A pulled resume note that this desk's own unconsumed note replaces is now
  reported as kept, not dropped silently.
- `aello archive` says that `aello pull` recreates the blueprint from the
  mirror left in git, and `aello archive --project DIR` refuses a DIR that does
  not hold the env, instead of archiving only the blueprint.
- `aello unarchive` of a renamed archive dir brings the blueprint back under
  the dir's name, with its handoff, inbox and transcripts; a dir name that is
  not a valid blueprint name is refused. It reads a persona path in a
  hand-made archive's `mirror/blueprint.toml` as `custom`, never as a file to
  read.
- `aello note` run outside a session no longer delivers silently to a
  placement in the current directory when the env is placed elsewhere too; it
  asks for `--project` and lists every placement. Its errors name the `aello
  config` command to run instead of config.toml, and say when there are no
  blueprints yet.
- `aello note <Env>@<machine>`: a route that exits without reading the note
  fails with an error that names the env, the machine and the route's
  command, not a bare 'Broken pipe'.
- placements.json is written to a temporary file and renamed into place, so
  parallel `aello run`s no longer wipe the registry. A registry that lists
  only moved or deleted projects falls back to the search of home, so rename
  and archive find the env; what it finds is added, and a project that is only
  away stays listed. One project under two spellings (a relative or `..` path,
  a symlinked home) counts as one placement: `aello note` and `archive` no
  longer ask for `--project` over it, `remove` no longer names the current
  project's env as one left elsewhere, and the TUI lists it once.
- An empty `AELLO_CONFIG_DIR` or `AELLO_ARCHIVE_DIR` counts as unset.
- `aello search` finds quotes and backslashes in a tool call's input, Windows
  paths included. `aello docs`, `list` and `search` piped into a reader that
  closes early (`| head`) exit quietly instead of panicking.
- `aello` with no terminal (ssh without -t, a script, `aello | cat`) says the
  TUI needs one and exits 1, before the update check and with nothing on
  stdout, instead of panicking.
- TUI: when p, A, u, L or a run fails, the TUI waits for enter so the printed
  reason (git's, for one) can be read before it comes back.
- TUI: ctrl+c quits; other ctrl chords no longer run their plain key's action
  (ctrl+d asked to delete, ctrl+u updated, ctrl+p pulled).
- TUI: `r` reaches the end of a session longer than 65535 wrapped lines, its
  picker's times say they are UTC, and back from a resumed session the TUI
  shows the blueprints, not a stale session picker.
- TUI: a long blueprint name or claude-* model no longer runs into the next
  column; the delete and archive confirmations wrap to show their whole text,
  `(y/N)` included, on a narrow terminal or with a long name; the detail pane
  says `now`, not `now ago`, for a session under a minute old; a reload walks
  home once, not twice, for a blueprint that has never been placed.
- Status line: the colour follows the percent as shown, so a displayed 70% is
  amber and 90% red. A limit window whose reset time has passed is left out,
  not shown with a negative countdown.
- Docs: the README lists the requirements (a Claude plan, git, Python 3.9 or
  newer, the platforms with binaries), says what each role writes into a
  project and that envs run with permissions bypassed, warns that a pulled
  repo's mirror and notes become instructions to the agent, and says how to
  uninstall. `docs/upgrading.md` leaves `aello docs`, since 0.2 was never
  public; its Windows notes are now a section of troubleshooting. The
  reference, guide, skills and troubleshooting pages match this release.

## [0.3.35] — 2026-11-21

- `r` in the TUI shows what was said in the highlighted session, under the
  list of sessions: your prompts and slash commands and Claude's replies,
  opened at the last message. PgUp and PgDn scroll back through it. Tool
  calls, their results and thinking are left out, and only the last 16 MB of a
  transcript is read, so a 629 MB one opens in under 0.2 s.

## [0.3.33] — 2026-11-18

- The guard hook denies `git add .` when the dot is followed straight by `;`,
  `&`, `|` or `)`, as in `git add .; git commit -m x`. It only caught the dot
  before a space or the end of the line.
- `d` in the TUI drops the deleted blueprint from the placement registry
  (`placements.json`), the way `aello remove` does. Before, its projects
  stayed in the registry.
- The TUI's key hints wrap onto a second line when the terminal is narrower
  than the 148 columns they need. Before, the hints past the right edge
  (`L login`, `u update`, `? docs` and `q quit` at 100 columns) were cut off.
- `aello mirror` and `aello persona --from` print words where they printed an
  arrow: `Mirrored demo to <dir>` and `persona gen2 (<date>) written to
  <file>`.

## [0.3.30] — 2026-11-15

- Claude Code keeps its own transcripts 5 days instead of 10
  (`cleanupPeriodDays`). An env still holding aello's old 10 moves to 5 on its
  next `aello run`; a value you set yourself stays. The session archive in
  contextdb is not touched by this.
- The TUI uses words where it drew glyphs: `here` marks an env placed in this
  directory (it was a filled dot), `>` the selected row, `< role >` the
  choices in the form, and the key hints say `left/right` and `up/down`.
- `A` in the TUI archives the selected blueprint after a `y`, the way `aello
  archive <name>` does: the env dir, notes and transcripts move to the
  archive. `d` still only removes the blueprint and leaves the env dir.
- The seeded `renovate.json` lets Renovate merge the weekly minor and patch
  PR once its checks pass, which releases it; a major still waits for you.
  aello's own two green PRs had sat unmerged for 27 days. A project that
  already has its `renovate.json` keeps it: add `"automerge": true` to the
  minor and patch rule by hand.
- aello says when a newer release is out: `aello run` prints `aello 0.3.31 is
  out (this is 0.3.30): aello update` before it starts Claude, and the TUI
  header shows `0.3.31 is out: u updates`. GitHub is asked at most once a day
  (`update-check.json` in the config dir), with three seconds to answer. A
  desk had run 0.3.26 for nine days after 0.3.27 shipped.
- `aello search <text>` looks through every archived transcript in contextdb,
  newest session first: when, project and env, session id, who said it, the
  text around the match and the transcript's path. Until now aello wrote that
  archive at every session end and nothing read it. It searched a measured
  475 MB (82 transcripts) in 2 seconds.
- `aello prune <days>` deletes the archived sessions older than that, after
  showing how many and how large they are; it asks unless `--yes`. Nothing
  trimmed the archive before. Claude Code's own transcripts are not touched.

## [0.3.29] — 2026-11-15

- The guard's `git add`, `git commit` and `git push` rules read that git
  command's own arguments. Before, a flag of a later command on the line
  matched, so `git push origin main && rm -f build.log` was denied as a
  force-push and `git add src/a.rs && cd . && ls` as `git add .`. In a
  measured transcript archive 4 of the 14 distinct `git add` denials were of
  that kind.
- A machine route that exits before reading the note is reported as `the
  route ... failed` with its exit status. Before, depending on timing, the
  error was `Broken pipe`; that race also failed the release's test job once.

## [0.3.28] — 2026-11-15

- The guard's env-dir rule needs the env dir as an argument of that `rm -r`.
  Before, an `rm -rf` of anything plus a `.claude-env-` later on the line
  matched, so `rm -rf $S/site && ... ls .claude-env-dev` was denied. All 5
  such denials in a measured transcript archive were of that kind; none
  deleted an env dir.
- The launch note for a memory note changed on both desks says what works.
  It said "take the mirror's with `aello restore`", but the same launch had
  already mirrored this desk's copy over it, so restore took nothing. It now
  names the committed version: `git diff` shows both, `git checkout` of the
  file then `aello restore <name>` takes the other desk's.
- `aello note <Env>@<machine>` with an empty route in `config.toml` says so
  and names the `aello config` line that sets it. Before, it crashed with
  `index out of bounds`.
- `aello unarchive <name>` finds its way back to a project whose path holds a
  space. Before, the path was cut at the space and unarchive asked for
  `--project`.
- The seeded `ci.yml` installs a prebuilt `cargo-audit` instead of compiling
  it on every run, which took 329 of a 400-second job. A project that already
  has its `ci.yml` keeps it: take the `taiki-e/install-action` step by hand.

## [0.3.27] — 2026-11-06

- The status line is one row again: model, effort, context, plan limits and
  the cache warning. The notes row (sent, received, waiting, read, handoff
  waiting) is gone; it told nothing the inbox handling does not already do.
  A limit window the plan does not have is left out, so a verified Ultra
  account, which has no 5-hour window since 2026-10-30, shows `7d` alone.
- Plans are named as Anthropic names them now: `aello plan max` and `aello
  plan ultra` (Max 5x and Max 20x until 2026-10-30). The old names still
  parse from `config.toml` and on the command line and are stored as the new
  ones. Claude Code still knows the tiers by their old ids, so the launch
  environment is unchanged.

## [0.3.25] — 2026-11-05

- Sessions stop asking before the obvious. The per-prompt rules now say that
  running with permissions bypassed is the go-ahead: a fix, the tests, the
  commit, the push, the release, the deploy, a note sent or a note that
  arrived are done and reported, never offered as a yes/no step, and the
  closing "what next" decision is gone. A question stays only before deleting
  what cannot be brought back, before spending money, or when the request
  reads two ways. The seeded working-style memory no longer says "ask short,
  ask often"; an env that still holds that seed word for word gets the new
  one (and its index line) on the next `aello run`; an edited copy stays.
  Open notes found at session start are finished in the first reply, not
  mentioned.

## [0.3.24] — 2026-11-05

- The guard's `*.NOTE.md` rule needs the file as the redirect target or the
  argument of `rm`, `mv`, `tee` or `sed -i`. Before, a `2>&1` anywhere earlier
  on the line plus a `.NOTE.md` later matched, so `git push 2>&1 | tail -1; ls
  Dev.NOTE.md` was denied (a case of 2026-11-01, reproduced on 2026-11-05).

## [0.3.23] — 2026-11-05

- A note that arrives is handled in the same reply. The SessionStart and
  UserPromptSubmit hooks now tell the session to run the note-read skill
  alongside the user's message. Before, they said to mention the note and wait
  to be asked, which cost the user an extra message each time.

## [0.3.22] — 2026-11-04

- An env placed before 0.3.21 now gets the guard's new matcher: `aello run`
  updates the matcher of a hook group it already wrote instead of skipping
  it. Under 0.3.21 such envs kept `Bash|Write|Edit`, so PowerShell, Read and
  Grep never reached the guard.
- The guard no longer denies an `aello note` whose text names a guarded file
  or rule: the body of a quoted heredoc fed to `aello note` is skipped, since
  it is neither run nor expanded. Everything else in the command is still
  checked, as is an unquoted heredoc, which the shell expands.

## [0.3.21] — 2026-10-29

- `aello config` prints `config.toml` with the token hidden; `aello config
  <key>` reads one dotted key, `aello config <key> <value>` sets it
  (`machine`, `machines.vps.note`, `plan`, `contextdb`) and `--unset <key>`
  removes it. It refuses `oauth_token` (that is `aello login`'s) and names a
  key it doesn't know instead of saving nothing. The `/note` skill tells the
  user to set the machine and routes this way.
- The guard hook also covers `PowerShell`, `Read` and `Grep`, and denies any
  read or edit of aello's own `config.toml` (Linux, macOS and Windows paths, or
  the config dir) with a pointer to `aello config`. A `Get-Content` of it had
  put the shared token in a transcript on 2026-10-23. Measured in a
  headless session: the Read tool and a Bash `head` of the file were both
  denied.

## [0.3.19] — 2026-10-23

- `aello archive <name>` retires a blueprint without losing it: the env dir,
  root notes and transcript archive move to `~/archive/aello-envs/<name>/`
  with a copy of the mirror, the blueprint and an `ORIGIN` line, and the
  blueprint leaves `config.toml`. `aello archive` lists the archive and
  `aello unarchive <name> [--project DIR]` brings one back. It reads an
  archive laid out by hand on 2026-10-20 as well.
- `.githooks/pre-push`, seeded beside `pre-commit` in every git project: when
  `gh repo view` says the remote is public, it refuses a push whose tree holds a
  private IP, an email address, a home path with a username, a credential
  assignment or a key, and prints each `file:line`. Without `gh` it says so and
  lets the push through. The pre-commit hook stays narrow for private repos.
- The response rules say a small, local, reversible fix is made, verified and
  reported, never described and left waiting for a go; a question comes only
  before something irreversible or outward-facing. An env had found the cause
  of a broken shortcut and asked permission for a ten-line fix.
- `aello note <Env>@<machine>` sends a note along that machine's route,
  `[machines.<machine>] note = "<command using {env} and {from}>"` in
  `config.toml`: the note goes to the command's stdin, signed
  `<env>@<this machine>`, and a failing command fails the note. `@` this
  machine stays local. The `/note` skill lists the routed machines in place of
  the ssh line, and `/note-read` answers a `<env>@<machine>` note the same way.
  A leading UTF-8 BOM on stdin (PowerShell 5.1 pipes) is dropped.
- `aello persona <name>` without `--from` prints the persona generation and
  whether the mirror's `persona.CLAUDE.md` is the same text.
- `aello restore` renames a blueprint whose mirror spells the name in another
  case (`dev`, mirror `Dev`) before restoring. Before, the blueprint
  kept the local casing on Windows and found no mirror on Linux.
- rustls-webpki 0.103.16 and webpki-roots 1.0.10: clear RUSTSEC-2026-0381
  and 0382 (distrusted intermediates), which failed the dependency audit in CI.
- `aello remove` also drops the blueprint from `placements.json`. Before, a
  removed env's projects stayed in the registry.
- The `/note` skill sends a note to an env on another machine over ssh,
  `ssh <alias> 'aello note <Env> --from <env>@<machine>'` with the note on
  stdin, when the user names the machine or the project's `CLAUDE.md` says that env lives there.
  `/note-read` says that a `## from <env>@<machine>` note is answered the same way.
- `machine = "<name>"` in `config.toml`, a top-level key: this machine as the
  other machines' ssh aliases name it. The `/note` skill signs cross-machine
  notes `<env>@<machine>` with it; unset, the skill says `<machine>` and how
  to set it.
- `/sync` leaves a mirror alone that the project's `.gitignore` covers
  (`git check-ignore`): it stays on disk only. Before, staging it failed.

## [0.3.18] — 2026-10-15

- `/sync`'s docs step also covers any doc `CLAUDE.md` names as the
  maintainer's (a site, a content module, a wiki page), so a project can
  declare extra docs that every sync keeps current.

## [0.3.17] — 2026-10-15

- The maintainer's first `/sync` finishes a fresh project in one run: it
  stages every project file for the first commit, creates the GitHub repo
  private with `gh repo create` when there is no `origin`, pushes with an
  upstream, and ends as `not live` when `## Deploy` says nothing is live yet.
  Before, preflight only offered `gh repo create` and stopped. If `gh` is
  missing or not logged in, the sync names the command to run and stops.
- A contributor follows its project: with an `origin` it pulls and pushes as
  before; without one it commits and reports local only, and its placement
  skips `VERSION`, `.gitattributes` and `.github/`.
- `/sync`, `/handoff` and `/note-read` carry `model: opus` and `effort: high`,
  so they run on Opus at high effort whatever the blueprint's model; Claude
  Code returns to the session model and effort on the next prompt. `/note`
  stays on the session model because Claude sends notes mid-task.

## [0.3.16] — 2026-10-15

- rustls 0.23.46: clears the four RUSTSEC-2026-0346 to 0349 advisories
  of 2026-10-14 that failed the dependency audit in CI.

## [0.3.15] — 2026-10-15

- New role `local`: a maintainer for a project with no remote. It scaffolds
  the docs and, when there is a `.git`, the pre-commit hook, but never
  `VERSION`, `.gitattributes` or `.github/`. Its `/sync` refreshes memory and
  docs, mirrors, checks for sensitive content, commits and deploys, and never
  fetches, pulls or pushes; without a `.git` it skips the commit. Switch an
  env with `aello edit <name> --role local`.

## [0.3.14] — 2026-10-14

- Every env launches with `CLAUDE_CODE_IDLE_COMPACT_MIN_TOKENS=100000`, so
  Claude Code's idle compaction (fires about 54 minutes into an idle session,
  while the prompt cache is still warm) covers conversations from 100k tokens
  instead of the 200k default. The timer and the on-switch are Anthropic's;
  this threshold is the only local knob, and 100k is its floor.

## [0.3.13] — 2026-10-13

- The seeded CI workflow runs pytest whenever a Python manifest is present
  and fails when nothing is collected. Before, its file guard used `ls` on
  three globs, which fails when any one is missing, so a repo with tests only
  under `tests/` never ran them and stayed green.
- The seeded CI workflow finds a `package.json` up to two levels below the
  root and runs the npm steps there.
- The seeded pre-commit hook refuses OpenRouter keys. Hook v2: a placed v1
  copy is replaced on the next run.

## [0.3.12] — 2026-10-12

- `aello remove` takes a cline blueprint left by 0.2. Before, it refused with
  the same "only claude is supported now; remove it" error as `run`, so the
  entry could not be removed at all.

## [0.3.10] — 2026-10-11

- Docs: a Windows install line in the README, and the guide says a project
  must be a git repo before the first run and that `/sync` offers
  `gh repo create` when there is no origin.

## [0.3.9] — 2026-10-05

- Launch no longer brings back a memory note the env deleted: the mirror keeps
  deleted notes, and launch took every note the env lacked as another desk's.
  A note changed only in this env is no longer reported as changed in both.
  An env placed by 0.2 takes nothing from its mirror on its first 0.3 launch,
  memory or resume note, since it can't tell another desk's work from what it
  deleted or already consumed; `aello restore` still takes it all.
- `aello update` gives the download 600s in total, where it failed after 120s
  without data. directories 6, sha2 0.11, toml 1, ratatui 0.30 and ureq 3;
  files aello writes and the TUI are unchanged.

## [0.3.8] — 2026-10-03

- `aello edit --rename` moves the env dir, mirror and root notes in every
  project the placement registry knows, and the `--mirror-dir` mirror, instead
  of only the current project. A rename to the same name is refused, and the
  no-flags error names `--effort`. `aello list` sizes the MODEL column to the
  longest id. `aello remove --purge` says when it leaves a `--mirror-dir`
  mirror behind. `tests/cli.rs` covers add, list, edit and remove.
- `aello init` re-asks a rejected name, model, persona or role instead of
  failing after the last prompt, and its model hint names fable and `claude-*`
  ids. `aello plan` with no argument says that `aello run` will ask; the plan
  prompt says the plan can be changed later. Tests cover init, plan and persona.
- `aello update` with an expired or wrong GitHub token says so and names the
  fix, instead of a bare status code. On Windows a failed final move puts the
  running binary back, so the install path is never left empty.
- The maintainer `/sync` docs step now builds the ground truth first (every
  `--help`, the shipped hook, skill and template files, UI keys, tools shelled
  out to) and checks it against the docs both ways, instead of reading the docs
  for plausibility. Two stale lines had survived 6 and 8 syncs that way.
- Docs rewritten against the binary: the README walks from install to the
  first handoff; `docs/guide.md` is a day with two envs; new `docs/reference.md`
  lists every command, flag, config key, written file, settings key, hook, env
  var, TUI key and status line field; new `docs/troubleshooting.md` maps
  symptoms to fixes; `docs/upgrading.md` gains Windows notes. `aello docs` and
  the TUI's `?` carry the two new pages.
- The release commit heads the CHANGELOG's `## [Unreleased]` entries with the
  version it publishes, in this repo and in the `version.yml` that maintainer
  and contributor roles seed. Before, seven releases shipped under one
  Unreleased section.

## [0.3.1 – 0.3.7] — 2026-10-02 – 2026-10-03

- Hooks find the inbox and handoff beside the env dir, not in the session's
  working directory, so a session started in a subdirectory still sees them.
- The release commit bumps `Cargo.lock` along with `VERSION` and `Cargo.toml`,
  so a build after `git pull` no longer leaves `Cargo.lock` modified.
- `aello pull` (TUI: `p`): `git pull --ff-only`, then every mirror under
  `claude-internal/` that carries a `blueprint.toml` gets its blueprint created
  in this desk's `config.toml` when missing (model, effort, role, persona kind)
  and its env placed, seeded from the mirror. The mirror now writes that file
  on every sync; a path persona is recorded as `custom`, since the mirror
  carries the text. `.aello.toml` gains `role` and `claude_md`; `aello mirror`
  takes them from `config.toml` when the blueprint is there, so an env not run
  since the upgrade does not mirror as `standalone`.
- Two desks without `aello restore`: `aello run` on an env that already exists
  takes from the pulled mirror what is safe to take — notes and commands only
  in the mirror, notes the other desk changed while this env's copy stayed as
  last synced, and the resume note once per version. A note changed on both
  desks is kept and named. The session start says what arrived. The record of
  what both sides last agreed on is `<env>/.aello-mirrored.json`. `aello
  restore` remains the take-everything command. `*.HANDOFF.md` and `*.NOTE.md`
  join `.claude-env-*` in the project's `.gitignore`. Seeding
  `.github/renovate.json` says again that it needs the Renovate GitHub App.
- TUI: `u` restarts aello into the new version right after the update instead
  of asking for `q` and `aello`. The process is replaced in place (on Windows
  the new one runs and the old exits with its code). When nothing is newer the
  status says so.
- `/note-read` takes the inbox with `aello note --take` (the shell `mv` broke on
  Windows paths), answers senders with the note skill instead of leaving that to
  you, and also covers notes an earlier `/note-read` left open in `inbox/`; the
  session start announces those open notes.
- TUI: two columns show what waits on each env across every project it is
  placed in (`✉N` notes, `handoff`) and when its last session was; a detail
  pane under the list shows the selected env's persona, mirror, placements
  with their waiting notes, open inbox files and last two sessions. The
  persona column moved into that pane. A left panel lists every env in every
  project it is placed in, most recently used first, with the same notes,
  handoff and last-session fields. Waiting notes are written out (`4 notes`,
  `handoff waiting`) in the TUI and the status line; the `✉`, `✓`, `→` and `←`
  glyphs are gone, since not every terminal font has them. Limit resets read
  `(4h12m)` instead of `↻4h12m`.
- `/sync` now ends with the project live: the maintainer role runs the
  `## Deploy` section of `CLAUDE.md` after the push, and when there is none it
  finds the deploy path or asks once and writes the section. Its docs step
  checks a list (every command, config key, hook, skill, screen and file has a
  home) instead of only diffing this session's changes.
- Blueprints have an `effort` (low, medium, high, xhigh, max; default high),
  written to the env's `effortLevel` on every run like the model: `aello add
  --effort`, `aello edit --effort`, and a field in the TUI form. `fable` joins
  the model names. `includeCoAuthoredBy` is set to false on envs that don't
  set it, since the env is already the commit author.
- New envs also get the review-style memory note (one piece per reply, old vs
  new shown, measurements cited).
- Three new hooks. `guard.py` denies, with a reason, what the rules already
  forbid: `git add -A`/`-u`/`.`, `git commit -a`, `--no-verify`, force-push,
  resolving a rebase, shell edits of `*.NOTE.md`, deleting an env dir, and
  Write/Edit inside the env dir outside `projects/` (memory) and `inbox/`.
  `handoff-check.py` reads a just-written `*.HANDOFF.md` and reports words over
  400, missing sections and shas back to the model. `attention.py` rings the
  bell in the pane's tty when Claude waits for input, so tmux flags the window.
- The handoff is consumed only on a fresh start. A resumed or compacted
  session used to eat it too, so the next fresh session got nothing; now it is
  announced there and left in place.
- Reply rules: the TL;DR may run to 50 words, steps are as many as the work
  needs (checks and decisions included) and the closing `Next` step is gone.
- `/sync` and `/handoff` say under their title that only the user runs them, so
  an agent that opens the file stops instead of carrying it out.
- Statusline: a second row, labelled with this env's name, tracks notes from
  the last 7 days, sent (`→`) and received (`←`), each env marked waiting
  (`✉`) or read (`✓`), and ends with `handoff ✉` while `<name>.HANDOFF.md`
  waits for the next session. `aello note` logs deliveries to
  `<config dir>/notes.jsonl`.
- Statusline: limits show the time until they reset (`↻1h12m`) instead of a
  UTC clock; context and limits turn amber at 70% and red at 90%; `cache cold`
  appears when the next prompt will re-send the whole context.
- TUI: lists only the envs placed in the current folder, or all of them when
  none are; `F` toggles. Adding a blueprint switches to all so it is visible.
- `/note` works both ways: you can still type it, and Claude now sends a note
  itself whenever another env needs to act on or know something, instead of
  listing it as a step for you.
- Windows: the session archive uses long paths, so a deep project no longer
  silently fails to archive past 260 characters.
- `aello update` and `install.sh` work with the private repo: they authenticate
  with `GH_TOKEN`, `GITHUB_TOKEN` or the `gh` login. The README's install line
  now fetches the script through `gh api`.
- contextdb moves out of `~/aello/contextdb` (inside the 0.2 checkout, where
  deleting the checkout would delete every archive) to the platform data dir,
  `~/.local/share/aello/contextdb` on Linux. `aello run` moves existing archives
  file by file and never overwrites; an explicit `contextdb` in `config.toml` is
  left alone.
- Statusline: effort level on the first row.
- TUI: back to the 0.2 colours, black with an orange primary.
- The closing `Next` step now says Claude does it on "go", and must be work
  Claude can start right away, not something waiting on the user or a release.
- contextdb now also archives a session's subagent transcripts, into
  `<ts>_<sid8>_subagents/` beside the main transcript.

## [0.3.0] — 2026-10-02 — rewrite

A clean rewrite of aello 0.2.51: about 3,100 lines of Rust and Python including tests, down from
about 26,000. Existing `config.toml` files and envs carry over. The first
`aello run` migrates each env.

- Kept 1:1: env placement, settings self-heal, persona handling, memory seed,
  role scaffolding, pre-commit hook, the mirror and its restore paths, the
  shared login, plan env vars, launch flags, commit attribution, contextdb.
- New `aello note`: delivers `/note` messages. Env names are matched
  case-insensitively and an unknown name is refused, the target project is
  found in any repo, and inboxes are only ever appended to.
- New `aello mirror`: the deterministic mirror step that `/sync` runs.
- New: a running session is told about notes that arrive mid-session.
- Rewritten skills, based on what the transcript archive showed:
  - `/handoff` is capped at 400 words.
  - `/sync` commits aello's own scaffold, pulls with `--rebase --autostash`,
    skips build artifacts, and has a wider sensitive-content rule.
  - `/note-read` runs when you ask Claude to read your notes.
- Rewritten response rules: a one-sentence TL;DR, decisions with a
  recommended option, steps that stand alone, and a closing `Next:` step.
- contextdb no longer deletes Claude Code's transcript, so `--resume` keeps
  working.
- The statusline shows plan limits and context only.
- The TUI is smaller: run, resume, add, edit, delete, login, update and docs.
- Removed: voice, token accounting, `check`, `github-setup`, vault, Cline,
  `/twosentences`, the PostCompact hook (SessionEnd already archives the full transcript).
