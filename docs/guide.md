# Guide

A day with two envs in one repo, start to finish. Every command and message
below is what the current version does; the [reference](reference.md) lists
the rest.

## Morning: two blueprints

A blueprint is a named agent in aello's `config.toml`: model, persona, role,
effort. Make one that owns the project and one that only contributes:

```sh
aello add coder    --model opus   --claude-md coder --role maintainer
aello add reviewer --model sonnet --role contributor
aello list
```

```
NAME      MODEL   EFFORT  ROLE          PERSONA
coder     opus    high    maintainer    coder
reviewer  sonnet  high    contributor   none
```

`coder` gets the bundled coder persona as its `CLAUDE.md`; `reviewer` gets
none. Both default to effort `high`. The role decides what `/sync` does and
what the first run scaffolds into the project:

| role | scaffolds when absent | `/sync` |
|---|---|---|
| maintainer | `CHANGELOG.md`, `CLAUDE.md`, `README.md`, `docs/`, `VERSION`, the version and CI workflows, `.github/renovate.json`, `.githooks/pre-commit`, `.githooks/pre-push`, `.gitattributes` | memory, all docs against a checklist (plus any doc CLAUDE.md names as the maintainer's), mirror, commit, push (the first sync creates the GitHub repo, private, when there is no `origin`), deploy per `## Deploy` in CLAUDE.md |
| contributor | `CHANGELOG.md`; when there is a `.git`: `.githooks/pre-commit`, `.githooks/pre-push`, `.gitattributes`; only when the project has an `origin`: the GitHub files (`VERSION`, the workflows, `.github/renovate.json`) | memory; `CHANGELOG` in the docs step; mirror; sensitive-content check; commit, push; without an `origin` it commits and reports local only |
| local | `CHANGELOG.md`, `CLAUDE.md`, `README.md`, `docs/`, and `.githooks/pre-commit`, `pre-push` and `.gitattributes` when there is a `.git` | memory, all docs against a checklist (plus any doc CLAUDE.md names as the maintainer's), mirror, commit (no push; skipped without a `.git`), deploy per `## Deploy` in CLAUDE.md |
| standalone | only the `.gitignore` lines every role gets | none |

## Placing them

For a role that syncs, make the project a git repo first: aello never runs
`git init`, and it seeds the git hooks only when `.git` exists. (A standalone
env needs no git; a local env's `/sync` skips the commit without it. Inside a
git repo, `aello run` needs git to check that the env dir is not committed.)
Run in a subdirectory of a repo, it seeds neither the git hooks nor `.github/`,
which git and GitHub read only at the root, and says so. For a brand-new project,
`git init` first; the maintainer's first `/sync` then commits every project
file and, when there is no `origin`, creates the GitHub repo private with
`gh repo create` and pushes, all in that one run (`gh` must be logged in; the
sync names the command to run when it is not). The local role is the
exception: it wants no remote, and without a `.git` its `/sync` skips the
commit and does everything else. Open two tmux panes in the project and run
one in each:

```sh
cd ~/my-project && aello run coder
cd ~/my-project && aello run reviewer
```

Each run creates `.claude-env-<name>/`, a Claude Code config dir with its own
`settings.json`, hooks, skills and memory, then launches `claude` with
`CLAUDE_CONFIG_DIR` pointed at it. The project's `.gitignore` gains
`.claude-env-*`, `*.HANDOFF.md` and `*.NOTE.md`. The run that seeds
`.github/renovate.json` (a maintainer's, or a contributor's with an `origin`)
prints one note: Renovate does nothing until its GitHub App is installed on
the repo.

Claude's first lines in each pane are the hook's banner, "You are running
under aello", naming the env and its config dir. Under the prompt sits the
status line:

```
Opus 5.5 · high · ctx 16% · 5h 38% (4h12m) · 7d 41% (3d12h)
```

Model, effort, context used, and the plan's limits with the time until each
resets. A verified Ultra account has no 5-hour window, so only `7d` shows.
They turn amber at 70% and red at 90%. `cache cold` appears when the next
prompt re-sends the whole context at full price.

Every commit an env makes is authored as the blueprint, `coder <coder@aello.local>`,
so `git log` shows who did what.

## Working

Each pane is a normal Claude Code session with a few rules injected on every
prompt: lead with the answer, no plans, end with a TL;DR and numbered steps you
answer by number. Plan mode is denied. A guard hook denies `git add -A`,
`git commit -a`, `--no-verify`, force-pushes, resolving a rebase, hand
edits of `*.NOTE.md` or the env dir, and opening aello's `config.toml` by its
path, which holds the token (`aello config` shows it with the token hidden);
it guards against accidents and is not a barrier. When a session waits for
you, the pane's tmux window is flagged.

Tell the reviewer about a change without leaving the coder pane:

```
/note reviewer the auth change in src/login.rs is ready for review
```

Claude writes `reviewer.NOTE.md` at the project root through `aello note`.
The reviewer's running session hears about it on its next prompt; a session
started later is told at boot how many notes wait and from whom. Claude can
also send a note on its own when another env needs to act. In the reviewer
pane:

```
/note-read
```

moves the inbox into `.claude-env-reviewer/inbox/`, acts on each note,
answers the sender with `/note` when something needs saying, and deletes the
file once every note is handled.

Inboxes stack: a second note is appended, never overwrites. Nothing but
`/note-read` deletes one.

## Evening: hand off and sync

In each pane, when you stop:

```
/handoff
/sync
```

`/handoff` writes `<name>.HANDOFF.md` at the project root: goal, what was done
and the commit subjects, what is next, what waits on you, gotchas. A hook
checks it stays at 400 words or fewer, has the Goal, Done this session and Next
sections, and names no commit shas (subjects instead). The next fresh
`aello run <name>` in this project boots with the note and deletes the file
(a headless `aello run <name> -p ...` leaves it for the next interactive one).
The TUI shows `handoff` on the blueprint's row, and `handoff waiting` in its
detail pane, until then.

`/sync` for the maintainer updates memory, checks CLAUDE.md, README, CHANGELOG
and `docs/` against the project itself, runs `aello mirror`, reads everything
about to be staged for keys and logins, stages by explicit path, commits with
an `Env: coder` trailer, rebases, pushes (creating the private repo first when
there is no `origin`), then deploys what `## Deploy` in CLAUDE.md says; a
Deploy section that says nothing is live yet ends the sync as `not live`. For
the contributor the docs step is CHANGELOG only, and there is no deploy; it
still mirrors, checks and commits, and without an `origin` it reports local
only. For local it is the maintainer's list without
the rebase and push: the commit stays in the repo, and without a `.git` it is
skipped. A standalone env has no `/sync`.

`aello mirror` snapshots the env into `claude-internal/<name>/`, tracked in
the repo: generated skills, memory, commands, the persona as
`persona.CLAUDE.md`, the handoff as `handoff.md`, and `blueprint.toml` with
model, effort, role and persona kind. Memory and commands are unions: a note
only in the mirror is another desk's work and is never pruned. If the repo is
public, `/sync` stops before staging the mirror; send it to a private repo's
checkout with `aello edit coder --mirror-dir ~/private-notes`. That gives the
blueprint one mirror, `~/private-notes/coder/`, so use it in one project: a
second project gets a blueprint of its own.

## Another desk

```sh
git clone <repo> && cd my-project
aello pull
```

`aello pull` runs `git pull --ff-only`, then for every `claude-internal/<name>/`
with a `blueprint.toml` creates the blueprint this desk lacks and places its
env, seeded from the mirror: its skills, memory, commands, persona and the
handoff. The generated skills are then rewritten unless `.aello-keep` marks
them kept. `aello run coder` there boots with yesterday's resume note.
A repo's `claude-internal/`, `*.NOTE.md` and `*.HANDOFF.md` become
instructions to an agent running with permissions bypassed, so pull and run
only in repos you trust.

Back on the first desk the next morning, `git pull` (or `aello pull`) first:
a desk that works on without it ends in a conflict on the mirror's
`MEMORY.md` at its next `/sync`, which the skill stops at and reports. Then
`aello run coder` takes from the mirror whatever the other desk added or
changed since this desk last synced: new memory notes and skills of your own,
notes changed there while this copy stayed as last synced, and the resume
note once: the note this desk wrote goes when the other desk consumed it, and
the other desk's own takes its place. That is read from the mirror's git
history, so switching branches never costs the note here. `/sync` takes the
same way before it writes, so a pull in an open session is not written over. A note changed on
both desks is kept and named, and the session is told what arrived. Memory
and your own skills are a union: a note deleted on one desk comes back from a
desk that still has it, so delete it on each. `aello restore coder` takes
everything the mirror holds — the resume note included when there is one —
except a differing persona, which it reports. The kept note is mirrored out by that same launch,
so the other desk's version is then the committed one: `git diff` on the file
in the mirror shows both, and `git checkout` of it followed by `aello restore
coder` takes theirs.

Notes cross machines too. Name this machine and give each other machine a route
in `config.toml` (`aello config machine laptop-main`, `aello config
machines.vps.note "ssh vps ~/.local/bin/aello note {env} --from {from}"`), then `aello note SysAdmin@vps` (or `/note SysAdmin@vps`) sends
along it:

```toml
machine = "laptop-main"

[[blueprints]]
# ...

[machines.vps]
note = "ssh vps ~/.local/bin/aello note {env} --from {from}"
```

The route is any command that takes the note on stdin: ssh straight to
`aello note`, or a script that drops it in a queue the target machine pulls.
Give the other machine's aello by its full path, as here: a command run by
ssh does not get the login shell's `PATH`, so a bare `aello` installed in
`~/.local/bin` is usually not found there.
The `/note` and `/note-read` skills need nothing else: the routed machines are
written into `/note` on every run, and a note from another machine arrives
under `## from <env>@<machine>`, which is also where the answer goes.

## Later

- **Resume a session**: `aello run coder --resume` for the latest, or `r` in
  the TUI to pick one by date, with its last messages shown under the list.
- **One prompt, no session**: `aello run coder -p "summarise CHANGELOG.md"`.
- **Pass flags to claude**: `aello run coder -- --verbose`.
- **Replace a persona** once the env has written a better one:
  `aello persona coder --from better.md`. The blueprint becomes `custom` and
  `run` never overwrites the file again; a project it has not run in yet
  starts with no persona.
- **Retire an env** without losing it: `aello archive reviewer` moves its env,
  notes and transcripts to `~/archive/aello-envs/reviewer/` and drops the
  blueprint; `aello archive` lists what is there, `aello unarchive reviewer`
  brings it back.
- **Find what a past session said**: `aello search "wireguard"` lists every
  archived session of any env that holds the text, newest first, with who said
  it and the transcript's path. `aello prune 90` deletes archived sessions
  older than 90 days, after showing how much that is.
- **Change a blueprint**: `aello edit reviewer --role maintainer --effort max`.
  It applies on the next run. `--rename` moves the env dir, mirror and notes in
  every project the placement registry knows that holds its env dir (or that a
  home search finds when the registry knows none), and names any it could not
  reach. On another desk,
  `git pull`, then the same `aello edit <old> --rename <new>`.
- **Keep your own skill edit**: put an empty `.aello-keep` beside its
  `SKILL.md`; aello then leaves that skill alone.
- **Update aello**: `aello update`, or `u` in the TUI, which restarts into the
  new version. `aello run` and the TUI header say when a newer release is out.
