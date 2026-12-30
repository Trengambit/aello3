# Reference

Everything aello accepts, writes and shows. The [guide](guide.md) is the
narrative; this is the list.

## Commands

```
aello                                              TUI
aello init                                         login, plan, then a first blueprint
aello login                                        store the shared login (runs `claude setup-token`), then ask the plan
aello plan [pro|max|ultra|team|enterprise|unknown]   show or set the plan behind the login
aello config [key [value] | --unset key]          show config.toml with the token hidden, or get, set or remove one key
aello add <name> --model M [--claude-md coder|none|custom|PATH] [--role maintainer|contributor|local|standalone] [--effort low|medium|high|xhigh|max]
aello list [--json]
aello edit <name> [--rename N] [--model M] [--claude-md P] [--role R] [--effort E] [--mirror-dir PATH|-]
aello remove <name> [--yes] [--purge]
aello archive [name] [--project DIR] [--yes]
aello unarchive <name> [--project DIR]
aello run [name] [--resume [id]] [-p|--prompt prompt] [-- claude args]
aello pull [--project DIR]
aello restore <name> [--project DIR]
aello persona <name> [--from FILE] [--project DIR]
aello note <Env>[@<machine>]... [--from NAME] [--project DIR] < note.md
aello note --take [--project DIR]
aello mirror
aello search <text>
aello prune <days> [--yes]
aello docs [name]
aello update [--force]
aello completions bash|zsh|fish|powershell|elvish
aello statusline                                      hidden: render the status line from Claude Code's JSON
```

A relative `--project` is made absolute before anything records it.
`aello list --json` prints the blueprints as a JSON array with `name`,
`model`, `claude_md`, `role`, `effort` and, when set, `mirror_root`; `agent`
appears only for a non-`claude` blueprint.

- `login`: runs `claude setup-token`, echoes its output with the token hidden,
  and keeps the token, ANSI colour or not. When it cannot read one it asks for
  a paste; a line that is not an `sk-ant-` token is refused (`that is not an
  sk-ant- token — nothing saved`), and a blank line cancels.
- `add`: a model is an alias (`opus`, `sonnet`, `haiku`, `fable`, `default`) or
  a full `claude-*` id. Names are ASCII letters, digits, `-` and `_`, up to 64
  characters, unique case-insensitively, not starting with `-`, and not a
  Windows device name; a blueprint an older version let start with `-` can
  still be removed (`aello remove --yes -- -x`) or renamed (`aello edit
  --rename x -- -x`). `--claude-md` defaults to `none`. A persona path, here,
  in `edit --claude-md` or in the `init` wizard, is stored absolute with `~`
  expanded, and on Linux and macOS with `..` and the symlinks in its dir
  resolved (a persona file that is itself a link stays that link), so it
  still works after the dir it was typed in is moved or deleted. It is read
  on every run, so the file must stay where it is; the
  env's `CLAUDE.md` is written from it once. `--mirror-dir` is stored the same
  way.
  `--role` defaults to `standalone` (the `init` wizard offers `maintainer`).
  `--effort` defaults to `high`.
- `edit`: changes reach an env on its next run, except `--claude-md` on an env
  that already has a `CLAUDE.md`: a run never overwrites an existing persona
  (use `aello persona <name> --from <file>`). `--rename` also moves the env
  dir, in-project mirror and root notes in every project the placement registry
  knows that holds its env dir now (or that a home search finds when the
  registry knows none), and the `--mirror-dir` mirror; a registered project it
  could not reach (away, or its env dir gone)
  is named, with the move to make by hand when it is back. On each other desk,
  `git pull`, then the same `aello edit <old> --rename <new>`; an `aello pull`
  there first would create the new name beside the old one. With a
  `--mirror-dir`, a rename to a name whose mirror already exists there is
  refused, unless the blueprint has an env on this machine and no mirror under
  the old name is left: then another desk's rename already moved it. `--mirror-dir` must be the working tree of a git repo; `-` resets
  to the in-project mirror. Changing `--mirror-dir` — or combining it with
  `--rename` — moves the mirror from its old location; if the destination
  already holds one, that one is used and the old one is named. That mirror is one folder, `<dir>/<name>/`, so it
  is one project's: the first one the blueprint ran in on this machine, also
  after that project moves. In any other project the env runs without a mirror
  and says so, its `/sync` skips the mirror step, and `aello mirror` and
  `aello restore` refuse there. Give each project a blueprint of its own.
- `remove`: asks unless `--yes`. `--purge` also deletes the env dir and
  in-project mirror in the current project; a `--mirror-dir` mirror is left and
  named, and so is a mirror behind a symlinked `claude-internal`. The blueprint's entry in `placements.json` is dropped, and each env
  dir it leaves in another project is named: `Left <dir> (delete it by
  hand)`.
- `archive`: retires a blueprint without losing it. Into
  `~/archive/aello-envs/<name>/` go the env dir (`env/`), a copy of the mirror
  (`mirror/`; the original stays where git tracks it), the root notes, the
  env's transcript archive (`contextdb-<project>/<name>/`), `blueprint.toml`
  and `ORIGIN` (`project=<dir>  repo=<url>  retired=<date>`). Then the
  blueprint leaves `config.toml` and `placements.json`. Asks unless `--yes`;
  several placements need `--project`, which must hold `.claude-env-<name>`.
  The mirror left in git brings the blueprint back at the next `aello pull`
  unless you `git rm -r` it; archive says so. Without a name it lists the
  archive. `AELLO_ARCHIVE_DIR` overrides `~/archive/aello-envs`; empty, it
  counts as unset.
- `unarchive`: the reverse, into `--project` or the `project=` in `ORIGIN`.
  Refuses when a blueprint or env dir of that name exists. Reads an archive
  made by hand too: `blueprint.toml` from `mirror/` when there is none at the
  top, and a bare `project=` name asks for `--project`. The blueprint takes
  the archive dir's name, so a dir renamed to `dev-old` comes back as
  `dev-old`, and so do its root notes and transcript archive: `dev.HANDOFF.md`
  and `dev.NOTE.md` come back as `dev-old.HANDOFF.md` and `dev-old.NOTE.md`; a
  dir name that is not a valid blueprint name is refused. A
  hand-made archive with no `blueprint.toml` of its own is described by its
  `mirror/blueprint.toml`, where a persona path becomes `custom` and is never
  read; the `blueprint.toml` that `aello archive` wrote is yours and comes
  back as it is, persona path included. Whatever already existed at the destination is left in the archive
  and named. The one exception is the mirror copy when a mirror is already
  there: `aello archive` left the mirror in place (an outside `--mirror-dir`
  one, or one a moved project took along), so it is the same or newer and the
  copy is dropped. Only another project's own in-project mirror is left
  alone, with the copy kept in the archive. When the folder the env left is
  gone, the project moved: its memory and sessions are filed under the new
  path, and it says so. Into another project while the first still stands,
  the env starts without that project's memory.
- `run`: the name is optional with exactly one blueprint. `--resume` alone
  continues the latest session; `aello run --resume <name>` runs that blueprint
  and resumes its latest session (any other value is a session id). `-p` runs
  one prompt headless and exits, and only Claude's output goes to stdout. A
  blueprint whose `agent` is not
  `claude` is refused. So is placing a maintainer, contributor or local
  blueprint in your home dir, where it has no env yet: `not placing '<name>'
  in your home dir: only a standalone blueprint may run there ...`; a standalone
  one runs there. In a git repo or a subdirectory of one, an env dir the repo
  has committed is refused (`<dir> is committed in this repo — aello only uses
  env dirs it created ...`); if the project is inside a git work tree and git
  cannot answer that check, the run is refused rather than guessing. A
  symlinked `<name>.HANDOFF.md` is refused for every role. Likewise
  `claude-internal/`, the mirror directory itself, a symlink at the mirror's
  `memory/`, `skills/`, `commands/`, `persona.CLAUDE.md`, `handoff.md` or
  `blueprint.toml`, and a symlinked `.gitignore`, `.gitattributes`,
  hook in `.githooks`, `.github` or `.github/workflows` that aello would have
  to write through (`<path> is a
  symlink — aello does not write through links here; remove it first`; for
  `claude-internal` it adds `to keep mirrors outside the project, use aello
  edit <name> --mirror-dir <git checkout>`). A scaffold link that already
  holds what aello would write is only read, and a linked `.githooks` is left
  alone: no hook is seeded or turned on there, and the env's first run says
  so. Those mirror links are refused before anything is read from them, on the
  first run in a fresh clone and by `aello restore` too. A symlink nested
  *inside* `memory/`, `skills/` or `commands/` is skipped — never read or
  copied — and does not fail the run. Without `python3` (`python` on Windows) on
  PATH, or when it runs and fails, it warns that no hook will run and
  launches anyway; with one older than 3.9 it names the version and warns
  that three hooks will fail (before 3.6 they are unsupported: most do not
  parse, and the rest rely on newer APIs). A headless run
  (`-p`, or claude's own `-p` or `--print` after `--`) sets `AELLO_HEADLESS=1`
  for the hooks: the resume note is not consumed, and it and the launch's
  report of what came from the mirror wait for the next interactive start. Run in a subdirectory of a git repo, the run that
  scaffolds it names the repo root, where the git hooks and `.github/`
  belong: `note: <dir> is inside the git repo <top>: aello seeds its git
  hooks and .github/ only at a repo root, where git and GitHub read them. Run
  aello from <top> for both.` `run`, `edit` and `remove` answer
  a name that differs from a blueprint only in case with `did you mean
  '<Name>'?`.
- `pull`: `git pull --ff-only`, then every `claude-internal/<name>/` with a
  `blueprint.toml` gets its blueprint created when missing and its env placed.
  Plain files in `claude-internal/`, such as `.DS_Store`, are skipped. A
  mirrored persona that is not `coder`, `none` or `custom` becomes `custom`
  and is never read as a file. On a branch with no upstream it skips the git
  pull: `Nothing to pull: no upstream for this branch — placing the mirrors as
  they are.` A repo git cannot read (a broken `.git` file, or git's 'dubious
  ownership' on a shared drive) stops it with git's own error: `git cannot
  read <project>: <git's message>`. Fails if the pull fails or a mirror name
  collides with a blueprint.
- `restore`: takes memory, skills and commands from the mirror into an existing
  env (it refuses when no env dir is there: run the blueprint first), and the
  resume note when the mirror has one. A persona that differs is kept and the command to
  take the mirror's is printed. A mirror whose name differs only in case
  (`SysAdmin` for a local `sysadmin`) renames the blueprint to match first.
- `persona`: without `--from`, prints the env's persona generation and whether
  the mirror's `persona.CLAUDE.md` is the same text. With it: refuses an empty
  file, writes the env's `CLAUDE.md`, bumps `persona.gen`, and sets the
  blueprint's persona to `custom`: a project it has not run in yet starts with
  no persona.
- `note`: stdin is the note. Targets are blueprint names, matched
  case-insensitively; an unknown one is refused with suggestions. Inside a
  session, an env placed in the session's own project (the env dir's parent,
  even when the session has cd'd into a subdirectory) gets the note there.
  Otherwise every placement counts, the current directory's included: the
  placement registry, then four levels under home when the registry knows
  none; several placements need `--project`. One project under two spellings
  (a relative or `..` path in `placements.json`, a symlinked home) counts as
  one placement. An inbox that is a symlink is refused before any target is
  written. `--from` names the sender
  (default: the env the command runs in). `--take` moves this env's
  `<name>.NOTE.md` into `$CLAUDE_CONFIG_DIR/inbox/` and prints the new path.
  A leading UTF-8 BOM is dropped. `<Env>@<machine>` runs that machine's
  `[machines.<machine>].note` command with the note on its stdin, signed
  `<env>@<this machine>` unless `--from` is given; `@` this machine stays
  local. An unknown machine is refused with the known ones, or with the
  `aello config machines.<m>.note ...` line that adds a route when there are
  none; a routed note needs this machine's name first (`aello config machine
  <name>`). The command's
  stdout and stderr pass through; a non-zero exit fails `aello note`, and so
  does a route seen to exit without reading the note: ``<env>@<machine>:
  the route `<command>` exited without reading the note (Broken pipe (os
  error 32))``. That is always seen for a note larger than the pipe buffer; a
  short one may already be in the pipe when the route exits. A route
  that queues (a spool the target pulls later) means accepted, not delivered:
  the far end checks the env name when it takes the note.
- `mirror`: runs inside an env (`CLAUDE_CONFIG_DIR` set); `/sync` calls it. It
  refuses a standalone blueprint, which keeps no mirror.
- `search`: looks for a text, ignoring case, in every archived transcript in
  contextdb, newest session first. Per session with a match: when, project and
  env, session id, the number of hits, up to three of them with who said it
  (`user`, `claude`, `thinking`, `tool` for a tool call, `result` for its
  output) and about 60 characters either side, then the transcript's path.
  A tool call's string inputs — nested objects and arrays included — are
  searched as written, so quotes and backslashes (Windows paths) match.
  The last line counts hits and transcripts searched, so no match and no
  archive read differently. Subagent transcripts are not searched.
- `prune`: deletes the archived sessions older than `<days>` days from
  contextdb (transcript, subagent transcripts and end record), after showing
  how many and how large they are. Asks unless `--yes`. It cannot be undone.
  Claude Code's own transcripts, which `--resume` reads, are not in contextdb
  and stay.
- `update`: downloads the release GitHub marks Latest, without a login (no
  token or `gh` is used), verifies it against the release's `SHA256SUMS`, and
  replaces the running binary. It never installs a release older than the
  running build: `Already on <version> (latest release <latest>). (--force
  reinstalls.)`. `--force` installs the Latest release whatever its version.

## Environment variables

| variable | role |
|---|---|
| `AELLO_CONFIG_DIR` | overrides the config dir; empty counts as unset |
| `AELLO_ARCHIVE_DIR` | overrides the archive root; empty counts as unset |
| `AELLO_BIN_DIR` | the installer's target dir (`install.sh` only) |
| `AELLO_CONTEXTDB` | set by a launch for the hooks; not a setting — use `contextdb` in `config.toml` |
| `AELLO_HEADLESS=1` | set by aello for a headless run, so hooks leave the resume note and mirror report for the next interactive start |

## config.toml

In the config dir (below). Written by `init`, `login`, `plan`, `config`, `add`,
`edit`, `remove`, `pull`, `archive`, `unarchive`, `persona --from`, a
`restore` that renames to the mirror's casing, the first `run` that asks the
plan, and the TUI. `aello config` prints it with the token
hidden; `aello config machines.vps.note "ssh vps ~/.local/bin/aello note {env} --from {from}"`
sets a dotted key and `--unset machines.vps` (or `--unset
machines.vps.note`) removes one; an empty value is refused. A save rewrites
the file from what aello read: comments and keys it does not know are
dropped, and a symlinked `config.toml` becomes a regular file. Blueprints change
through `edit`, the token only through `login`.

| key | meaning |
|---|---|
| `contextdb` | where transcripts are archived; `~` allowed. Default: the platform data dir. |
| `oauth_token` | the shared login from `aello login`, passed to every env |
| `plan` | `pro`, `max`, `ultra`, `team`, `enterprise` or `unknown` (`max-5x` and `max-20x`, the names before 2026-10-30, still read) |
| `machine` | this machine as the other machines' ssh aliases name it (`vps`, `laptop-main`); a top-level key, above the first `[[blueprints]]`. Routed notes are signed `<env>@<machine>` with it |
| `[machines.<name>].note` | how a note reaches machine `<name>`: a command, split on whitespace (no shell), `{env}` and `{from}` filled in, the note on its stdin. Listed in every env's `/note` skill. Over ssh, name the other machine's aello by its full path: a command run by ssh does not get the login shell's `PATH`. Example: `note = "ssh vps ~/.local/bin/aello note {env} --from {from}"` |
| `[[blueprints]].name` | the blueprint |
| `.model` | alias or `claude-*` id, written to the env's `settings.json` |
| `.agent` | `claude`; anything else is refused at run and cannot be edited (only removed or archived — 0.2 Cline blueprints) |
| `.claude_md` | `coder`, `none`, `custom`, or a path |
| `.role` | `maintainer`, `contributor`, `local`, `standalone` |
| `.effort` | `low`, `medium`, `high`, `xhigh`, `max`; passed to Claude as `--effort` and written as `effortLevel` |
| `.mirror_root` | directory holding `<name>/` mirrors instead of `claude-internal/`; one project per blueprint |

Keys 0.2 used and 0.3 does not (`vault`, `cline`, a blueprint's `caps`/`voice`)
are dropped on the next save.
`AELLO_CONFIG_DIR` overrides the config dir; empty, it counts as unset. A
parse error names the line but never quotes it, since it may hold the token.

## Files aello writes

Config dir: `~/.config/aello` on Linux, `~/Library/Application Support/aello`
on macOS, `%APPDATA%\aello\config` on Windows.

| file | holds |
|---|---|
| `config.toml` | above |
| `placements.json` | which projects each blueprint has been run in; `edit --rename` and `aello note` use it, `remove` and the TUI's `d` drop the blueprint from it. Updates hold a lock, merge into a fresh read, and rename a temporary file into place, so parallel runs keep every placement. A blueprint whose recorded projects are all gone is searched for under home, and what that finds is added; the gone ones stay listed, since a project may only be away (a drive not mounted) |
| `placements.json.lock` | the advisory lock file held while `placements.json` is updated; empty |
| `notes.jsonl` | one line per **local inbox** delivery; a note routed to another machine is not logged here |
| `update-check.json` | when GitHub was last asked for the newest release, and its answer; asked at most once a day |

Env dir `<project>/.claude-env-<name>/`, gitignored, `CLAUDE_CONFIG_DIR` for
that session. Some entries are created only when used:

| file | holds |
|---|---|
| `.aello.toml` | name, model, effort, role, persona kind, mirror root of this placement |
| `settings.json` | see below |
| `.claude.json` | `hasCompletedOnboarding: true` when a shared login exists, so Claude skips its wizard |
| `CLAUDE.md` | the persona, written once |
| `persona.gen` | `gen<N> <date>`, bumped by `aello persona` |
| `hooks/*.py` | the seven hooks, rewritten every run |
| `skills/<name>/SKILL.md` | the four skills, rewritten every run unless `.aello-keep` sits beside one; `.aello-nomirror` keeps a skill out of the mirror |
| `commands/` | your slash commands; mirrored, never pruned; appears once the env or mirror has one |
| `projects/<encoded cwd>/memory/` | Claude's memory for this project; seeded once with two notes on working and review style (an unedited working-style or review-style note is brought up to date) |
| `inbox/` | notes taken by `/note-read` and not yet finished; created on the first take |
| `.aello-mirrored.json` | hashes of the mirror at the last mirror/adopt, for the launch-time adopt; mirror-keeping roles only |
| `.aello-adopted` | what the last launch took from the mirror, read by the SessionStart hook; only after something was taken |
| `.notes-seen` | when the inbox was last announced, so the prompt hook reports only new notes; only after a note was announced |

Project root: `<name>.HANDOFF.md` (resume note, consumed at the next fresh
start) and `<name>.NOTE.md` (inbox), both gitignored.

Mirror `claude-internal/<name>/`, tracked, or `<mirror_root>/<name>/`:
`skills/` (aello's four as this desk writes them; your own a union across
desks, so deleting one takes deleting it on every desk; a linked folder there
is never taken), `memory/` and `commands/` (unions, with the same rule for a
deletion),
`persona.CLAUDE.md` (this desk's, written at every launch and `/sync`; a
brand-new env seeded from the mirror takes it as its `CLAUDE.md`, while an
existing env's persona is never replaced at launch: two desks with different personas rewrite it in turn),
`handoff.md`, `blueprint.toml` (model, effort, role, persona kind). A launch
and `/sync` (`aello mirror`) both take from the mirror before they write to
it: what another desk changed since this desk's last sync, where this copy
stayed as it was. The resume note is decided the same way: the root note this
desk already mirrored is removed when the mirror no longer holds it (another
desk consumed it) and replaced when the mirror holds a different one; a root
note written after the last sync is kept and mirrored. Removing or replacing
it takes proof: the git history of the mirror, on the branch checked out,
must have held this desk's note and moved on. A switched branch, a mirror
change that was discarded, or a mirror outside git shows an older mirror, and
the note here is kept, mirrored and named. A launch writes `blueprint.toml` only when it is missing;
`/sync` (`aello mirror`) always writes this desk's, so an `aello edit`
reaches the mirror at the next `/sync`. A launch that finds this desk's own
unconsumed `<name>.HANDOFF.md` keeps it over a different pulled resume note
and lists the pulled one as kept. A standalone blueprint keeps no mirror and
never seeds from or adopts one; one this env wrote under an earlier git role
is removed, with `removed <dir>: a standalone blueprint keeps no mirror (git
checkout restores it)`, and a same-named mirror a clone carries, which is
another desk's, is left alone. Of the skills, a launch adopts from the mirror
the ones of your own (any folder that is not one of the four generated
skills) and generated ones marked `.aello-keep`. aello never writes or prunes through a symlink here.

Scaffold, written only when absent. Every role: `.gitignore` lines
`.claude-env-*`, `*.HANDOFF.md`, `*.NOTE.md`. Maintainer, contributor and
local: `CHANGELOG.md`, and when `.git` exists a `.gitattributes` line
`.githooks/* text eol=lf` (where the GitHub files below are seeded, a new
`.gitattributes` starts with `* text=auto`, which normalises line endings for
the whole repo), `.githooks/pre-commit` (`aello-pre-commit v7`:
refuses staged provider keys and tokens (AWS, GitHub, Google, Stripe, Slack,
Anthropic, OpenRouter and OpenAI forms), private keys (armored, PuTTY, or
inside a JSON string as a service-account file holds one), SSH key files by
name (`id_rsa`, `id_ed25519` and the like), key and certificate bundles
(`.pem`, `.pfx`, `.p12`, `.jks`, `.keystore`, `.ppk`, `.kdbx`), credential
files (`.netrc`, `.pgpass`, `.htpasswd`), a port-knock sequence beside the
word "knock", and the env files `.env`, `.env.production`, `.env.prod` and
any `.env*.local`, in renamed files and paths with spaces too; `.env.example` and a checked-in
default such as `.env.development` pass) and `.githooks/pre-push`
(`aello-pre-push v7`: asks `gh` whether the remote is public, by its URL and
then, for an ssh remote (scp-like or `ssh://`) whose host `ssh -G` resolves to
github.com or ssh.github.com, by the OWNER/REPO in it, so an ssh host alias such as
`git@github-work:o/r.git` is checked too; an https URL or another host
(GitLab, Gitea, a home server) is asked about by its URL only; if public,
refuses the tree at each commit being pushed — tracked files other than
`.githooks`, `package-lock.json` and `*.lock` — holding private IPs, email
addresses, home paths with a username, credentials or keys, and prints each
`file:line:` with the matched text. A credential counts only with a literal value: after `=`, one that
ends at a quote, whitespace or the end of the line (`password=... # comment`
and `--password=... -h db` count); after `:`, one that ends at a quote or the
end of the line; whatever the keyword's case (`DB_PASSWORD=`). So `token:
Option<&str>` and `token: string | null;` are not reported, nor is an unquoted
name on the right: a value of letters and underscores only after `:` or after
an `=` with a space beside it (`self.password = password`, `token:
SecretStr`), or an indexed name (`secret = secrets[0]`). So `password:
hunterhunter` needs a digit or a sign to be seen, while the same value in an
env file's `PASSWORD=` line, with no space at the `=`, counts. A value ends at the first of `. $ ( ) ; , < >`, so a
password holding one of those, and a keyword with more after it
(`SECRET_KEY=`), are not seen: the hook is a backstop for the common forms,
not a secret scanner. Placeholders (`example`, `xxx`, `noreply`, `git@`
remotes, `.local` addresses), the accounts stock containers and CI images run
as (`/home/user`, `/home/user1`, `/home/runner`, `/home/node`,
`/home/vscode`, `/home/ubuntu` and the like, matched whole), image names such
as `logo@2x.png` and package files such as `name@1.2.3.tgz` are judged on the
matched text alone and pass. The last two are the whole match and end in a
file type: an address at a numeric host, and a private IP after an `@`
(`ssh ubuntu@...`), are neither. A private key inside a JSON string counts as
a key when a full line of key material follows the marker, its line break
written `\n`, `\r\n` or escaped twice; a placeholder or a shortened example
does not. An address or path you publish on purpose has no switch: edit the
`allow=` line in `.githooks/pre-push` and delete the `aello-pre-push` marker
in its header, and aello leaves your copy alone from then on. Without `gh`, or when it cannot answer, it says which,
naming the OWNER/REPO it asked about or the URL, and lets the push through).
aello replaces only its own copies, when their header carries an older
version, and makes them executable. `core.hooksPath` is set to `.githooks`
only when nothing else claims the hooks: no hooks path is set in any scope,
the repo's own hooks dir (`git rev-parse --git-path hooks`, usually
`.git/hooks`) holds nothing but `*.sample` files, and every file in
`.githooks` is one of aello's current hooks. Otherwise aello leaves it alone,
and the run that writes or upgrades a hook, or is an env's first run in the
project (a fresh clone, say), prints `note: aello's git hooks in
.githooks are not active: <why>. To activate them: git config core.hooksPath
.githooks`. Maintainer, and contributor when the project has an `origin`:
`VERSION` (`0.1.0`), and, only at a repo root or in a project that is not yet
a git repo, since GitHub reads `.github/` only at the root,
`.github/workflows/version.yml` (bumps the patch
on every push to main or master and heads the CHANGELOG's Unreleased entries),
`.github/workflows/ci.yml` (detects Python, Node or Rust at run time, the
Node manifest up to two levels down; tests, audits; a Python project with no
test fails; the Node steps are npm's, and a pnpm, yarn or bun project, its
lockfile beside the manifest or at the root, is skipped with a notice, so the
run then tests nothing of it), `.github/renovate.json`. Maintainer and local: `README.md`,
`CLAUDE.md`, `docs/`.

contextdb: `~/.local/share/aello/contextdb` on Linux,
`~/Library/Application Support/aello/contextdb` on macOS,
`%APPDATA%\aello\contextdb` on Windows, or `contextdb` in config.toml. Layout
`<project dir name>/<env name>/<timestamp>_<first 8 characters of the session id>_transcript.jsonl`,
`_subagents/` and `_end.jsonl`; the full id is in the `_end.jsonl` record.
Claude Code's own transcripts stay in place. `aello search` reads it and
prints those 8 characters; nothing trims it but `aello prune`. Both read only
these three kinds of file in real folders: another file there is left alone,
and a linked folder is not followed.
A 0.2 `~/aello/contextdb` is moved here on the first run.

## settings.json

aello owns these keys and leaves every other key and hook alone. A file that
does not parse is left untouched, with a warning; one that starts with a UTF-8
BOM, as Windows editors write it, is read, and written without it the next
time aello changes the file.

| key | value |
|---|---|
| `model` | the blueprint's model |
| `effortLevel` | the blueprint's effort; `aello run` also passes `--effort <effort>` because current Claude Code ignores `effortLevel` in user settings for its current models |
| `includeCoAuthoredBy` | `false` when absent; the env is already the author |
| `cleanupPeriodDays` | `5` when absent or at aello's old `10` or `365`; any other value is yours |
| `statusLine` | `aello statusline`, unless you set your own |
| `hooks` | aello's seven groups: those whose command runs `$CLAUDE_CONFIG_DIR/hooks/<script>`. Your groups are kept, one that only shares a script name (your own `guard.py`) included; the exception is a script in the env's `hooks/` named like one aello 0.2 shipped and has retired (`speak.py`, `post-compact.py`, `duck.py`, `focus.py`, `notify.py`, `win_audio.ps1`): that file and its group are removed, so give your own another name. The `session-end.py` entry carries `"timeout": 60`, so a long session is archived before Claude Code exits (SessionEnd hooks get 1.5 s by default); a timeout you set there is kept |
| `skipDangerousModePermissionPrompt`, `permissions.defaultMode` | `true` and `bypassPermissions`, in a new file only |

## Hooks

Each is `python3 "$CLAUDE_CONFIG_DIR/hooks/<script>"` (`python` on Windows),
and needs Python 3.9 or newer. On Windows Claude Code runs those shell-form
commands through Git Bash; Git for Windows (or `CLAUDE_CODE_GIT_BASH_PATH`) is
required — without it the PowerShell fallback does not expand
`$CLAUDE_CONFIG_DIR`, and every hook, the guard included, fails silently.

| event, matcher | script | does |
|---|---|---|
| SessionStart | `session-start.py` | the banner; unread notes and open inbox files, counted, with the instruction to handle them in the first reply (it records the inbox time so the first prompt does not announce it again; an empty or heading-less file is not a note); what the launch adopted from the mirror; the resume note, consumed on a fresh start (one that is not valid UTF-8 too, bad bytes replaced), announced on resume or compact |
| UserPromptSubmit | `user-prompt-submit.py` | the response rules; when a note arrived since the last prompt, the instruction to run `/note-read` in this reply |
| PreToolUse, `EnterPlanMode\|ExitPlanMode` | `pre-tool-use.py` | denies plan mode |
| PreToolUse, `Bash\|PowerShell\|Write\|Edit\|Read\|Grep` | `guard.py` | denies opening aello's `config.toml` by its path or config dir (resolved from `AELLO_CONFIG_DIR` or the platform default; it holds the token, and `aello config` is the way in), including Grep of a parent folder that contains it, a guard against accidents, not a barrier; `git add -A`, `-u` or `.`; `git commit -a`; `--no-verify`, `git commit -n`, and setting or unsetting `core.hooksPath` (by `git config` or a `git -c` override, in any case; reading it and pointing it at `.githooks` pass, including `git -c core.hooksPath=.githooks`); force-push in every form (`-f`, `-uf`, `--force`, `--force-with-lease`, a `+ref`); `rebase --continue` or `checkout --ours/--theirs`; shell edits of `*.NOTE.md` (the file as a redirect target or the argument of `rm`, `mv`, `tee`, `sed -i`, or, where a command starts, PowerShell's `Remove-Item`, `Move-Item`, `Set-Content`, `Add-Content` or `Out-File`, or the aliases `ri`, `del` and `erase`); `rm -r`, or `Remove-Item -Recurse` (or `ri`, `del`, `erase`, `rd`, `rmdir` with `-r`), of an env dir (`git rm -r --cached`, which deletes nothing, passes); `git clean -x` or `-X`, which deletes the gitignored env dir, unread notes and resume note (a `-n` dry run passes); Write or Edit of a `*.NOTE.md` or inside the env dir outside memory (`projects/`), `commands/`, `inbox/` and a skill of your own in a folder under `skills/` (aello's four, in any case, are rewritten on every run); the path is judged after `..` is resolved. The git rules read past git's global options (`-C <dir>`, `-c <key=value>` with `user.name="A B"` too, `--no-pager`, `-p`), and the shell rules apply to the PowerShell tool as to Bash. A quoted `-m` commit message, also clustered as `-sm`, is text and not checked, unless it is double-quoted and holds an unescaped `$` or backtick; `-n` counts only as commit's own short flag, so `git commit -uno` and a `-m "$(head -n 1 f)"` message pass; nor is the body of a quoted heredoc fed to `aello note`, the note's text, never run. The rules are text heuristics: a read-only command that merely mentions a blocked phrase (for example `grep`ing for `git add -A`) is still denied |
| PostToolUse, `Write\|Edit` | `handoff-check.py` | after a `*.HANDOFF.md` is written: words over 400, a missing `## Goal`, `## Done this session` or `## Next` section, anything that looks like a commit sha |
| Notification, `idle_prompt\|permission_prompt` | `attention.py` | rings the bell in the pane's tty so tmux flags the window |
| SessionEnd | `session-end.py` | archives the transcript and subagent transcripts to contextdb, sha256-verified |

## The launch

`aello run` starts `claude` (on Windows, the `.cmd` shim is found too) with:

| env var | value |
|---|---|
| `CLAUDE_CONFIG_DIR` | the env dir |
| `AELLO_CONTEXTDB` | the contextdb dir |
| `CLAUDE_CODE_IDLE_COMPACT_MIN_TOKENS` | `100000`, so idle compaction covers sessions from 100k tokens |
| `GIT_AUTHOR_NAME`, `GIT_COMMITTER_NAME` | the blueprint name |
| `GIT_AUTHOR_EMAIL`, `GIT_COMMITTER_EMAIL` | `<name>@aello.local` |
| `CLAUDE_CODE_OAUTH_TOKEN` | the shared login, when set |
| `CLAUDE_CODE_SUBSCRIPTION_TYPE`, `CLAUDE_CODE_RATE_LIMIT_TIER` | from the plan, when set; otherwise Claude Code shows "Claude API" |

Your own `CLAUDE_CODE_OAUTH_TOKEN`, `ANTHROPIC_API_KEY`,
`ANTHROPIC_AUTH_TOKEN` and plan variables are removed first, so an env never
uses your personal login. Without a shared login, Claude asks the env to log
in and keeps the credential in the env dir. Arguments: `--continue` or
`--resume <id>`, `-p <prompt>`, `--thinking-display summarized`, `--effort
<effort>`, then anything after `--`. `--effort` is what applies the
blueprint's effort on current Claude Code models; `effortLevel` stays in
`settings.json` for older versions.

Before it starts, an interactive run says when a release newer than this
binary exists: `aello 0.3.31 is out (this is 0.3.30): aello update`. GitHub is
asked at most once a day, with three seconds to answer; offline, or when GitHub
does not answer, nothing is said. A headless run — `-p`/`--prompt`, or claude's
own `-p`/`--print` after `--` — never prints it and never asks the plan
question.

## TUI

`aello` with no arguments. The header names a newer release when there is
one (`0.3.31 is out: u updates`). Left panel, display only: every env in every
project, newest session first, with waiting notes, handoff and last session.
Right panel: the blueprints placed in this project, or all with `F` or when
none is placed here, with a detail pane for the selected one; a name longer
than 21 characters is cut there. Without a terminal on stdin and stdout (ssh
without `-t`, `aello | cat`, cron) it fails at once with `error: aello with
no arguments opens the TUI, which needs a terminal; see aello --help`, exits
with 1 and writes nothing to stdout.

| key | does |
|---|---|
| up/down, j/k | move through the blueprints |
| enter | run the selected blueprint here |
| r | pick one of its sessions to resume; under the list, what you and Claude last said in the highlighted one (pgup/pgdn scroll back through it). Times are UTC (`2026-12-09 09:11 UTC  <title>`); after the resumed session the TUI is back at the blueprints |
| a / e | add, edit a blueprint (tab moves between fields, left/right pick role and effort, enter saves, esc cancels; rename from the CLI). A new one is prefilled `opus`, `coder`, `maintainer`, `high` — unlike `aello add`, whose defaults are `none`, `standalone`, `high` |
| d | delete the blueprint after `y`, dropping it from `placements.json`; env dirs stay on disk |
| A | archive the blueprint after `y`, as `aello archive <name> --yes` does. The selected blueprint's env in this project is archived when it is placed here; a blueprint only placed elsewhere, or in several projects without one here, is left for `aello archive --project` on the CLI |
| F | all blueprints / only those placed here |
| p | `aello pull` in this project |
| L | `aello login` |
| u | update, then restart into the new version |
| ? | the bundled docs; tab or right for the next page, up/down or j/k to scroll, space, pgdn and pgup by a page |
| q, esc | quit |
| ctrl+c | quit, from any screen; no other ctrl chord does anything |

When `p`, `A`, `u`, `L` or a run fails, aello prints `error: <reason>` under
what the action printed (git's message, say), then `press enter to go back to
aello`; the TUI comes back with the error in its footer.

## Status line

One row under the prompt, rendered by `aello statusline` from what Claude
Code pipes in:

```
Opus 5.5 · high · ctx 16% · 5h 38% (4h12m) · 7d 41% (3d12h)
```

Model, effort, context used, and the plan's limits with time to reset: the
5-hour window where the plan has one, and the 7-day window. A verified Ultra
account has no 5-hour window, so only `7d` shows; a window whose reset time
has passed is left out too. Amber from 70%, red from 90%, as the percent is
shown. `cache cold` when the next prompt re-sends the whole context.

## Response rules

Injected on every prompt: lead with the answer, no preamble or hedging, never
present a plan. Running with permissions bypassed is the go-ahead: a fix, the
tests, the commit, the push, the release, the deploy, a note sent or a note
that arrived are done and reported, never described and left waiting for a
go. A question only before deleting what cannot be brought back, before
spending money, or when the request reads two ways. Each reply ends with:

```
TL;DR: <up to 50 words: what changed, how it was verified, what is open>
1. <a command in backticks, with what it should print>
2. <a check: where to look and what you should see>
3. <a decision: a) … (recommended) b) …>
```

As many steps as the work needs, often 5 to 10. Work Claude could start itself
is never a step, and a decision step appears only when the choice is yours.
Answer by number ("1 done, 3b").
