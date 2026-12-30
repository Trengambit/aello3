<p align="center">
  <img src="assets/readme/aello-mark.png" alt="aello" width="120" />
</p>

<h1 align="center">aello</h1>

<p align="center">
  <strong>One repo. Many rooms.</strong><br />
  Isolated Claude Code environments, like venvs for AI agents.
</p>

<p align="center">
  <strong>Isolated means config, not a sandbox.</strong> Early release (0.3); a new env starts with Claude Code's permissions bypassed — use it in repos you trust.
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-CLI-000000?logo=rust&logoColor=white" />
  <a href="https://github.com/Trengambit/aello3/actions/workflows/ci.yml"><img alt="CI: cargo test on Linux and Windows" src="https://github.com/Trengambit/aello3/actions/workflows/ci.yml/badge.svg?branch=main" /></a>
  <a href="https://github.com/Trengambit/aello3/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Trengambit/aello3?sort=semver" /></a>
  <a href="#license"><img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" /></a>
  <img alt="Status: early release 0.3" src="https://img.shields.io/badge/status-early%20release%200.3-FF6A00" />
  <a href="https://aello.8thfloorhq.com"><img alt="Website: aello.8thfloorhq.com" src="https://img.shields.io/badge/website-aello.8thfloorhq.com-000000" /></a>
</p>

<p align="center">
  <img src="assets/readme/hero.gif" alt="Animated capture of the aello TUI with the demo config: four blueprints — coder, reviewer, docs and scout — with their model, effort and role; the detail pane follows the selection; F to show all blueprints, arrows to move the selection, e to open the edit form for docs, and Esc back to the list." width="880" />
</p>

<p align="center">
  <em><strong>Captured on aello 0.3.42.</strong> The front door: <code>aello</code> with no arguments opens the TUI — press <code>F</code> for all blueprints, move with the arrows, <code>e</code> to edit, <code>Esc</code> to go back. Real TUI captures, annotated; demo config; sample data; session titles seeded.</em>
</p>

<p align="center">
  <a href="https://aello.8thfloorhq.com"><strong>Live site → aello.8thfloorhq.com</strong></a><br />
  <a href="docs/guide.md">Guide</a> · <a href="https://github.com/Trengambit/aello3/releases">Releases</a> · <a href="https://github.com/Trengambit/aello3/issues">Issues</a>
</p>

## Why aello

Claude Code works well in a repo. Two Claude Code agents in one repo usually share one config dir, one set of hooks, one memory and one git identity. aello gives each agent its own room: `.claude-env-<name>/`, a Claude Code config dir with its own settings, hooks, skills, memory and status line, and commits authored as the blueprint. Define the agent once — a blueprint, not a prompt — then place it in a project with `aello run <name>`. Hand work between rooms with notes, end the day with a handoff, and carry the room to another desk through a tracked mirror. One repo. Many rooms.

---

## Contents

- [Overview](#overview)
- [Demo](#demo)
- [The pipeline: a day with two envs](#the-pipeline-a-day-with-two-envs)
- [What every env gets](#what-every-env-gets)
- [Four roles](#four-roles)
- [Across desks](#across-desks)
- [Requirements and install](#requirements-and-install)
- [Quick start](#quick-start)
- [Command reference](#command-reference)
- [Configuration and files](#configuration-and-files)
- [Read this before you run](#read-this-before-you-run)
- [Updates, CI and releases](#updates-ci-and-releases)
- [Development](#development)
- [Contributing and community](#contributing-and-community)
- [Docs](#docs)
- [License](#license)
- [Acknowledgements](#acknowledgements)

---

## Overview

**aello is a Rust CLI for Claude Code.** You define **blueprints** once: a name, a model, a persona, a role and an effort. `aello run <name>` places one in the current project as `.claude-env-<name>/`, a Claude Code config dir of its own, and launches Claude in it with `CLAUDE_CONFIG_DIR` pointed at that directory. Each env has its own settings, hooks, skills, memory and status line; several agents can work in the same repo without sharing config, and each one's commits are authored as the blueprint.

Roles decide what a run scaffolds into the project and how far `/sync` goes. `aello` with no arguments opens the TUI; every command also works from the CLI. There is no daemon and no hosted service: aello is a local binary, your config, and files in your project.

### What isolated means

Each blueprint gets its own `.claude-env-<name>/` in the project: its own `settings.json`, hooks, skills, memory, persona and status line. That is **config isolation** — not an OS sandbox. Envs run as you, on the same machine, with the same filesystem and network reach, and share the login set with `aello login` (without one, Claude asks each env to log in). aello starts each new env with Claude Code's permissions bypassed: inside a session, Claude edits, commits and pushes without asking. An existing `settings.json` keeps the permissions you set. The guard hook is **a guard against accidents, not a security boundary**. Read [Read this before you run](#read-this-before-you-run).

### What aello is not

Not a sandbox, a separate user or a separate machine. Not a web app, a hosted service or a team/seat product. Not an agent framework or a multi-model router: it manages Claude Code environments only, the blueprint's `agent` must be `claude` (anything else is refused at run), and it needs Claude Code and a Claude plan. Not a replacement for git: aello never runs `git init`; it uses the repo you already have. And not a promise that every session is archived or every note is read — the limits are listed under [Across desks](#across-desks).

### The six stops

| # | Stop | Command or path | What happens |
|---|---|---|---|
| 01 | Blueprint | `aello add coder --model opus` | Name the agent; choose model, persona, role and effort. Defined once. |
| 02 | Env | `aello run coder` | `.claude-env-coder/` appears in the repo; Claude Code launches inside it. |
| 03 | Handoff | `/handoff` | A resume note for the next session; the skill asks for at most 400 words. |
| 04 | Sync | `/sync` | Memory, docs, mirror, sensitive-content check, commit, push, deploy. |
| 05 | Mirror | `claude-internal/coder/` | What the sync leaves behind: the room's state, tracked in the repo's git. |
| 06 | Next desk | `aello pull` | Another clone gets the same room; the next fresh `aello run` boots with the handoff. |

`/sync` above is the maintainer's nine steps. Roles set its reach — see [Four roles](#four-roles). The same loop is drawn in [the pipeline](#the-pipeline-a-day-with-two-envs) and on [the site](https://aello.8thfloorhq.com).

---

## Demo

**Captured on aello 0.3.42.** The terminal stills in this README are real captures from aello 0.3.42, and the hero GIF above animates the same TUI captures with explanatory captions, using the demo config described in [the pipeline](#the-pipeline-a-day-with-two-envs): four blueprints — `coder`, `reviewer`, `docs` and `scout` — in a demo project called `atlas`. The blueprints, placements, notes and session titles are sample data; session titles are seeded, and no live Claude conversation is shown or invented. `coder` and `reviewer` are the two rooms the day uses; `docs` is also placed in `atlas`, and `scout` is placed in a second demo project, `handbook`.

### The front door: the TUI

<p align="center">
  <img src="assets/readme/tui-home.png" alt="aello TUI home view on a dark terminal with all blueprints shown. The left pane lists all envs by last session — here coder on atlas with one note, here reviewer on atlas, here docs on atlas with one note, and scout on handbook. The right pane lists all four blueprints, coder selected; below is the coder detail pane: persona coder, mirror claude-internal/coder/, placement and one note, and two seeded session titles. A key legend runs along the bottom." width="880" />
</p>

<p align="center">
  <em><strong>The front door.</strong> <code>aello</code> with no arguments opens the TUI: every env and where it is placed, notes waiting, and the selected blueprint's detail. <code>F</code> toggles between all blueprints and those placed here; this capture shows all. Captured on aello 0.3.42; demo config; sample data; session titles seeded.</em>
</p>

The TUI needs a terminal. Keys: `↑`/`↓` or `j`/`k` move · `enter` run · `r` resume a session · `a` add · `e` edit · `d` delete (asks `y`) · `A` archive (asks `y`; archives this project's placement when the blueprint is here) · `F` all/here · `p` pull · `L` log in · `u` update and restart · `?` docs · `q`/`esc` quit · `ctrl+c` quit from any screen. Rename is CLI-only (`aello edit <name> --rename <new>`). The TUI shows `handoff` on a row until a fresh interactive session consumes the note.

### The CLI and the room

<p align="center">
  <img src="assets/readme/tui-edit.png" alt="The aello TUI with the EDIT BLUEPRINT form open over the blueprint list. The form shows Name: docs, Model: sonnet, Persona: coder, Role: local with the description 'owns the docs; commits when there is a .git, never pushes', and Effort: medium. The footer shows tab for the next field, left/right for role and effort, enter to save and esc to cancel." width="880" />
</p>

<p align="center">
  <em><strong>Edit in place.</strong> <code>e</code> opens a blueprint's name, model, persona, role and effort — <code>tab</code> moves between fields, left/right pick role and effort, <code>enter</code> saves, <code>esc</code> cancels. Captured on aello 0.3.42; demo config; sample data.</em>
</p>

<p align="center">
  <img src="assets/readme/cli-list.png" alt="Terminal output of aello list in the demo project atlas: NAME, MODEL, EFFORT, ROLE and PERSONA columns; coder opus high maintainer coder; reviewer fable high contributor none; docs sonnet medium local coder; scout haiku low contributor none." width="880" />
</p>

<p align="center">
  <em><strong>The blueprint schedule.</strong> <code>aello list</code> prints name, model, effort, role and persona. Captured on aello 0.3.42; demo config; sample values.</em>
</p>

<p align="center">
  <img src="assets/readme/tree-env.png" alt="A depth-2 tree of .claude-env-coder/: hooks with the seven hook scripts, projects with an encoded project folder, skills with handoff, note, note-read and sync, plus .aello-mirrored.json, .aello.toml, CLAUDE.md and settings.json." width="880" />
</p>

<p align="center">
  <em><strong>Inside a room.</strong> A depth-2 <code>tree</code> of <code>.claude-env-coder/</code>: seven hook scripts, four skills, the per-project memory folder, <code>settings.json</code>, <code>CLAUDE.md</code>, <code>.aello.toml</code> and the mirror record. At the project root (not in this listing) sit <code>claude-internal/coder/</code>, <code>coder.HANDOFF.md</code> and <code>coder.NOTE.md</code>. Captured on aello 0.3.42; demo config.</em>
</p>

### The site

<p align="center">
  <img src="assets/readme/website-home.png" alt="Screenshot of the aello.8thfloorhq.com landing page: the headline 'One repo. Many rooms.' with the repo plan and its named rooms on a dark background." width="880" />
</p>

<p align="center">
  <em><strong>The feature site.</strong> <a href="https://aello.8thfloorhq.com">aello.8thfloorhq.com</a>: one repo, many rooms, drawn as a plan. Screenshot; the plan's values are samples.</em>
</p>

No Claude conversation is shown: the session rows are seeded titles, and the demo was captured with a stub `claude` where a session would be launched. The test suite does the same for `aello run` — see [Development](#development).

---

## The pipeline: a day with two envs

This is the whole loop as one working day with the demo blueprints. The [guide](docs/guide.md) walks the same day in full, with the messages and edge cases.

<p align="center">
  <img src="assets/readme/pipeline.png" alt="The six-stop loop drawn as a diagram: Blueprint (aello add), Env (aello run coder), Handoff (/handoff), Sync (/sync), Mirror (claude-internal/), Next desk (aello pull), and a return path labelled 'the next session'." width="880" />
</p>

<p align="center">
  <em><strong>The six-stop loop.</strong> Blueprint → Env → Handoff → Sync → Mirror → Next desk, then back to the next session. Brand diagram, not a screenshot; the demo config's values are samples.</em>
</p>

### 01 · Install, then init

```sh
# install — see Requirements and install for every route
curl -fsSL https://raw.githubusercontent.com/Trengambit/aello3/main/install.sh | sh

aello init
```

With no blueprints, `init` runs `claude setup-token` when no shared token is stored, asks which plan the login is on (`pro`, `max`, `ultra`, `team`, `enterprise` or `unknown`), and asks for a first blueprint: name (default `coder`), model (`opus`), persona (`coder`) and role (`maintainer`); effort is always `high`. It writes `config.toml`. With a token already stored it skips login and plan; with blueprints already present it prints a message and exits before any login. A cancelled login stops `init` without saving a blueprint. `aello login` and `aello plan` redo the two halves later.

### 02 · Add the blueprints

```sh
aello add coder    --model opus   --claude-md coder --role maintainer
aello add reviewer --model fable  --role contributor
aello add docs     --model sonnet --claude-md coder --role local --effort medium
aello add scout    --model haiku  --role contributor --effort low
```

| Blueprint | Model | Effort | Role | Persona | In the demo |
|---|---|---|---|---|---|
| `coder` | `opus` | high | maintainer | coder | `atlas` |
| `reviewer` | `fable` | high | contributor | none | `atlas` |
| `docs` | `sonnet` | medium | local | coder | `atlas` |
| `scout` | `haiku` | low | contributor | none | `handbook` |

**Demo config — sample values.** `--claude-md` defaults to `none`, `--role` to `standalone` and `--effort` to `high`; `init` offers `maintainer`. Models take `opus`, `sonnet`, `haiku`, `fable`, `default` or a `claude-*` id; effort is `low`, `medium`, `high`, `xhigh` or `max`. `aello list` prints this schedule (screenshot above).

### 03 · Place and run two rooms

```sh
cd ~/work/atlas
aello run coder      # one tmux pane
aello run reviewer   # another pane
```

For the roles that sync, the project should already be a git repo: aello never runs `git init`, and it seeds its git hooks only where `.git` exists. Run in a subdirectory of a repo, it still places the env, but git hooks and `.github/` are seeded only at the repo root, and the run says so.

Each run creates or updates `.claude-env-<name>/` — settings, seven hooks, the four skills (three for a standalone blueprint), memory seeds and, for a mirror-keeping role, the mirror record — scaffolds the files its role owns, adopts from the mirror and then mirrors, and launches `claude` with `CLAUDE_CONFIG_DIR` pointing at the env. `inbox/` appears when `/note-read` first takes a note. The project's `.gitignore` gains `.claude-env-*`, `*.HANDOFF.md` and `*.NOTE.md`. The first run that seeds `.github/renovate.json` prints that Renovate does nothing until its GitHub App is installed.

### 04 · Work: `/note` and `/note-read`

In the `coder` pane:

```
/note reviewer the auth change in src/login.rs is ready for review
```

Claude calls `aello note reviewer ...`; the note is appended to `reviewer.NOTE.md` at the project root — notes are appended, never overwritten. The `reviewer` session, already running, is told on its next prompt; a session started later is told at boot how many notes wait. In the reviewer pane:

```
/note-read
```

moves the inbox into `.claude-env-reviewer/inbox/`, acts on each note oldest first, answers with `/note` when something needs saying, and deletes a file only when every note in it is handled. Claude can send a note on its own when another env needs to act. `/note <Env>@<machine>` routes a note to another desk — see [Notes across machines](#notes-across-machines). Only local inbox deliveries are logged, in `<config dir>/notes.jsonl`.

### 05 · End the shift: `/handoff`

```
/handoff
```

writes `<name>.HANDOFF.md` at the project root. The skill asks for at most 400 words, with `## Goal`, `## Done this session` and `## Next`; it uses commit subjects rather than shas. A PostToolUse hook flags overruns, missing sections or sha-like strings. The next **fresh interactive** `aello run <name>` reads the note at boot and removes it. A `--resume`, a compact, or a headless run (`-p`/`--prompt`, or claude's own `-p`/`--print` after `--`) leaves it in place; resume and compact announce "Handoff waiting". The TUI row shows `handoff` until then.

### 06 · `/sync`

```
/sync
```

The maintainer's nine steps: preflight; memory; docs; `aello mirror`; a sensitive-content read and, with an `origin`, a visibility check; stage by explicit path; commit with an `Env: <name>` trailer, `git pull --rebase --autostash`, push; deploy per `## Deploy`; a report of at most seven lines. A contributor's docs step is only its own `CHANGELOG` entry; it still mirrors, checks and commits (and pushes with an `origin`), and does not deploy. Local runs the maintainer list without fetch, pull or push and skips the commit without `.git`; standalone has no `/sync`. A maintainer's first sync commits the project files and, with no `origin`, creates a private GitHub repo with `gh` and pushes. A public repo holding the mirror stops the sync before staging; move the mirror with `--mirror-dir` instead.

`aello mirror` is a real subcommand: `/sync` calls it from inside the env.

### 07 · Mirror

```
claude-internal/coder/
├── blueprint.toml
├── handoff.md
├── memory/
├── commands/
├── persona.CLAUDE.md
└── skills/
```

`/sync` writes the tracked mirror with `aello mirror`: skills, memory, commands, `persona.CLAUDE.md`, `handoff.md` and `blueprint.toml`. It is committed with the repo like any other file. Memory and commands are unions: a note another desk added is never pruned here. Full details and caveats are in [Across desks](#across-desks).

### 08 · The next desk

```sh
git clone <repo> && cd atlas
aello pull
aello run coder
```

`aello pull` runs `git pull --ff-only` when the branch has an upstream, then for every `claude-internal/<name>/blueprint.toml` creates any missing blueprint and places its env seeded from the mirror — without launching Claude. Then `aello run coder` boots with yesterday's handoff. Already have the env? `aello restore coder` adopts the pulled mirror into it: memory, skills, commands and the resume note; a differing persona is kept and the command to take the mirror's is printed. `aello pull` does not discover `--mirror-dir` mirrors, and without a mirror in the repo it errors.

### 09 · The next morning

Back at the first desk, `git pull` (or `aello pull`) first. The next launch adopts whatever the other desk added or changed since this desk last synced; a note changed on both desks is kept and named. The loop closes: the next session starts again at 01.

---

## What every env gets

`aello run <name>` writes or reconciles everything below, and a run can be repeated: it reconciles what it owns. Some files are rewritten on every run; others are written once and then yours.

### Settings

`settings.json` is reconciled on every run. aello owns `model` and `effortLevel` from the blueprint; `includeCoAuthoredBy: false` when absent; `cleanupPeriodDays: 5` when absent or at aello's old `10` or `365` (any other value is left alone); `statusLine` set to `aello statusline` unless you set your own; and the seven hook groups. `aello run` also passes `--effort <effort>` so current Claude Code models apply the blueprint's effort (`effortLevel` remains for older Claude Code and as a record). **In a new file only**, it adds `permissions.defaultMode: bypassPermissions` and `skipDangerousModePermissionPrompt: true`; an existing `settings.json` keeps whatever you set. Every other key and your own hook groups are kept, and a file that does not parse is left untouched with a warning. Retired 0.2 hooks (`speak.py`, `post-compact.py`, `duck.py`, `focus.py`, `notify.py`, `win_audio.ps1`) are removed.

### Seven hooks

Seven hook scripts over six events (PreToolUse twice), installed under `$CLAUDE_CONFIG_DIR/hooks/` and run by `python3` (`python` on Windows). Each needs Python 3.9 or newer.

| Event · matcher | Script | What it does |
|---|---|---|
| SessionStart | `session-start.py` | Prints the banner; counts unread notes and open inbox files and tells the session to handle them in its first reply; reports what the launch took from the mirror; reads and removes the handoff on a fresh interactive start (announces "Handoff waiting" on resume or compact). |
| UserPromptSubmit | `user-prompt-submit.py` | Injects the response rules — lead with the answer, no plans, end with a TL;DR and numbered steps — and flags notes that arrived since the last prompt. |
| PreToolUse · `EnterPlanMode\|ExitPlanMode` | `pre-tool-use.py` | Denies plan mode. |
| PreToolUse · `Bash\|PowerShell\|Write\|Edit\|Read\|Grep` | `guard.py` | Denies common accidents: `git add -A`/`-u`/`.`, `git commit -a`, `--no-verify`, force-push, changing `core.hooksPath`, opening aello's `config.toml` by path, hand edits of `*.NOTE.md`, `rm -r` of an env dir, `git clean -x`, and writes inside the env outside your own areas. A guard against accidents, not a security boundary. |
| PostToolUse · `Write\|Edit` | `handoff-check.py` | Flags a `*.HANDOFF.md` over 400 words, missing `## Goal`, `## Done this session` or `## Next`, or a sha-like string. |
| Notification · `idle_prompt\|permission_prompt` | `attention.py` | Rings the bell on the pane's tty so tmux flags the window; a no-op outside tmux. |
| SessionEnd | `session-end.py` | Archives the transcript and subagent transcripts to contextdb, sha256-verified, with a 60-second timeout. Runs only when Python and the hook are working. |

### Four skills

Four generated skills; standalone gets three (no `/sync`). A run rewrites them unless an empty `.aello-keep` sits beside `SKILL.md`; `.aello-nomirror` keeps a skill out of the mirror; a skill folder of your own is mirrored and adopted by other desks. `/note` and `/note-read` are model-invocable; `/sync` and `/handoff` are user-only.

| Skill | Who runs it | Model · effort | What it does |
|---|---|---|---|
| `/sync` | You only | opus · high | The nine-step checkpoint for maintainer, contributor and local; standalone does not get it. |
| `/handoff` | You only | opus · high | Writes `<name>.HANDOFF.md`, the resume note; the skill asks for at most 400 words. |
| `/note <Env>[@machine]… [brief]` | You, or Claude when another env needs to know | session model | Writes a note (under 300 words in the skill's rules; no credentials) and delivers it with `aello note`. |
| `/note-read` | You, or Claude when asked to read notes | opus · high | Runs `aello note --take`, reads the moved and earlier open inbox files, acts on each note, and deletes a file only when every note in it is handled. |

### Memory and persona

Memory lives per project path in `projects/<encoded cwd>/memory/`: two seeded notes, `working-style.md` and `review-style.md`, plus `MEMORY.md`. Seeds are written only when there is no `MEMORY.md` yet; an unedited seed note is brought up to date on a later run, and your edits are kept. The persona is `CLAUDE.md`, written once and never overwritten by `run`. `--claude-md coder` starts from the bundled coder persona; `none` starts with no persona. Replace it with `aello persona <name> --from <file>` — that sets the blueprint's persona to `custom` and leaves the file alone from then on. `aello edit <name> --claude-md …` sets the kind for an env that has no `CLAUDE.md` yet; it never replaces an existing persona. Commits are authored as the blueprint (`coder <coder@aello.local>`), and the co-author trailer is off.

### Launch and identity

`aello run` starts `claude` with `CLAUDE_CONFIG_DIR` at the env, `AELLO_CONTEXTDB` at the archive, git author and committer name set to the blueprint and address `<name>@aello.local`, the shared login token and plan variables when set, and `CLAUDE_CODE_IDLE_COMPACT_MIN_TOKENS=100000`. It first removes the shell's `CLAUDE_CODE_OAUTH_TOKEN`, `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN` and plan variables, so an env never uses your personal login; with no shared login, Claude asks the env to log in and keeps that credential in the env dir. Arguments: `--continue` or `--resume <id>`, `-p <prompt>`, `--thinking-display summarized`, `--effort <effort>`, then anything after `--`. A `-p` or `--prompt` run — or claude's own `-p`/`--print` after `--` — is headless: it sets `AELLO_HEADLESS=1`, does not ask the plan question, and does not check for a newer release.

### The status line

One row under the prompt, rendered by `aello statusline` from the JSON Claude Code pipes in:

```
Opus 5.5 · high · ctx 16% · 5h 38% (4h12m) · 7d 41% (3d12h)
```

Model, effort, context used, and the plan's limits with time to reset: the 5-hour window where the plan reports one, and the 7-day window. A window whose reset time has passed is omitted. Amber from 70%, red from 90%, as the percentage is shown; `cache cold` appears when the next prompt re-sends the whole context. The line above is a documented sample. `aello run` sets only `type` and `command` on `statusLine`, and only when it is absent or already points at `aello statusline`; your own status line is kept. `statusline` is the 22nd subcommand, hidden from `aello --help`.

### Notes, archive and search

Notes arrive at `<Env>.NOTE.md` at the target's project root and are handled by `/note-read`; a running session is told on its next prompt. At session end the SessionEnd hook (Python 3.9+) archives the transcript and subagent transcripts to contextdb, sha256-verified, and writes an `_end.jsonl` record. `aello search <text>` reads those archived transcripts only — newest first, up to three hits per session, with who said it and the transcript path; it does not search live Claude Code transcripts or subagent transcripts. `aello prune <days>` trims the archive by age, irreversibly, and leaves Claude Code's own transcripts alone. `aello archive <name>` retires a whole env; `aello unarchive` brings it back.

There is no archive for a session whose SessionEnd hook never ran: no Python, a killed process, or a hook that failed. `aello search` with no match and with no archive read differently; unreadable transcripts are skipped with a note.

---

## Four roles

A role is workflow, not a permission level: it does not change what Claude may do. aello starts each new env with Claude Code's permissions bypassed for every role (an existing `settings.json` keeps what you set). The role decides what the first run scaffolds into the project, what `/sync` does, and whether anything leaves the machine. `aello add` defaults to `standalone`; `aello init` offers `maintainer`.

| Role | Owns | Scaffolds when absent | `/sync` | Pushes |
|---|---|---|---|---|
| `maintainer` | The repo and its docs | `.gitignore` lines<br>`CHANGELOG.md`<br>`.gitattributes`<br>`VERSION`<br>`.github/workflows/{version,ci}.yml`<br>`.github/renovate.json`<br>`.githooks/{pre-commit,pre-push}`<br>`README.md`, `CLAUDE.md`, `docs/` | All nine steps: memory, all docs, mirror, sensitive-content check, commit, push, deploy, ≤7-line report; the first sync creates a private repo when there is no `origin` | Yes; a private repo when there is none |
| `contributor` | Its own `CHANGELOG` entry | `.gitignore` lines<br>`CHANGELOG.md`<br>`.gitattributes` and git hooks when `.git`<br>only with an `origin`: `VERSION`, workflows, `renovate.json`<br>no README/CLAUDE/docs | Memory; `CHANGELOG` in the docs step; mirror; sensitive-content check (plus a visibility check with an origin); commit; no deploy; report | With an `origin`; without one it commits and reports local only |
| `local` | The docs; no remote | `.gitignore` lines<br>`CHANGELOG.md`<br>`README.md`, `CLAUDE.md`, `docs/`<br>`.gitattributes` and hooks when `.git`<br>no `VERSION`/workflows/renovate | The maintainer list without fetch, pull or push; commits when there is a `.git`, skips the commit without one; deploys per `## Deploy` | Never |
| `standalone` | Nothing | Only the three `.gitignore` lines | None — no `/sync` skill and no mirror | Never |

- Every role adds the same three `.gitignore` lines: `.claude-env-*`, `*.HANDOFF.md`, `*.NOTE.md`.
- Git hooks are seeded only when the project has `.git`; `.github/` and git hooks are seeded only at the repo root (a project that is not a git repo yet is its own root, so `.github/` is seeded there). aello never runs `git init`.
- Scaffold files are written only when absent, with three exceptions: `.gitignore` lines are appended, a `.gitattributes` line is ensured, and aello's own git hooks are upgraded in place when the header's `aello-pre-commit vN` or `aello-pre-push vN` marker is older (currently v7).
- `core.hooksPath=.githooks` is set only when nothing else claims the hooks: no hooks path in any scope, `.git/hooks` holds only `*.sample`, and `.githooks` holds only aello's current hooks. Otherwise the run prints the `git config core.hooksPath .githooks` command to activate them.
- `.github/renovate.json` needs the Renovate GitHub App installed on the repo. Once it is, the grouped minor and patch PR auto-merges when its checks pass; a major waits.
- Roles are not permissions. aello creates every role's env with Claude Code's permissions bypassed, and the guard is against accidents.

---

## Across desks

A desk is a machine running aello. The mirror, notes and the handoff are how a room moves between sessions and between desks.

### The mirror

`claude-internal/<name>/` is tracked in the repo (or `<mirror_root>/<name>/` with `--mirror-dir`). It holds:

- `blueprint.toml` — model, effort, role and persona kind. A launch writes it only when missing; `/sync` always writes this desk's, so an `aello edit` reaches the mirror at the next `/sync`.
- `skills/` — aello's four as this desk writes them, plus your own skills. Generated skills are rewritten and pruned; a linked folder is never taken.
- `memory/` and `commands/` — unions across desks; another desk's notes and commands are never pruned.
- `persona.CLAUDE.md` — this desk's persona snapshot, written at every launch and `/sync`. A brand-new env seeded from the mirror takes it as its `CLAUDE.md`; an existing env's persona is never replaced at launch.
- `handoff.md` — the resume note, carried across.

A launch and `/sync` (`aello mirror`) both adopt from the mirror before they write to it: what another desk changed since this desk last sync, where this copy stayed as it was. Memory, commands and your own skills are unions — a note deleted on one desk comes back from a desk that still has it, so delete it on each. A differing persona is kept by `aello restore`, which prints how to take the mirror's. The mirror's resume note replaces or removes the root note only when the mirror's git history, on the branch checked out, shows this desk's note was there and moved on; a branch switch or a discarded mirror change leaves the root note in place and names it.

### Pull and restore

| Command | What it does |
|---|---|
| `aello pull [--project DIR]` | Runs `git pull --ff-only` when there is an upstream. Then, for every `claude-internal/<name>/blueprint.toml`, creates any missing blueprint and places its env seeded from the mirror — without launching Claude. Skips plain files; errors when there is no mirror. No upstream: places the mirrors as they are and says so. Does not discover `--mirror-dir` mirrors. |
| `aello restore <name> [--project DIR]` | For an existing env: takes memory, skills, commands and, when the mirror has one, the resume note. Keeps a differing persona and prints the command to take the mirror's. Renames the blueprint if the mirror differs only in case. The restored resume note is delivered at the next launch. |

`aello pull` reads only `claude-internal/*/blueprint.toml`, written by `/sync` since 0.3.6. On another desk, for a rename, `git pull` first and then run the same `aello edit <old> --rename <new>`; running `aello pull` there first would create the new name beside the old one.

### Notes across machines

Local notes are appended to `<Env>.NOTE.md`; a symlinked inbox is refused before any target is written. `aello note --take` moves this env's inbox into `$CLAUDE_CONFIG_DIR/inbox/`. Only local inbox deliveries go to `<config dir>/notes.jsonl`.

To reach an env on another machine, name this desk and give each other machine a route in `config.toml`:

```sh
aello config machine laptop-main
aello config machines.vps.note "ssh vps ~/.local/bin/aello note {env} --from {from}"
aello note reviewer@vps
```

`<Env>@<machine>` runs `[machines.<machine>].note`: a command split on whitespace with no shell, `{env}` and `{from}` filled in, and the note on its stdin. It prints `accepted by …` on success. A route that exits 0 after reading has **accepted** the note — that is not proof the target read it; a queuing route means accepted, not delivered. A failure names what already arrived. Set this machine's name with `aello config machine <name>` before routing. Over ssh, give the other machine's aello by its full path: a command run by ssh does not get your login shell's `PATH`. The `/note` skill lists the machines you have routes for, and a routed note is not logged in the sender's `notes.jsonl`.

### A separate mirror checkout

`aello edit <name> --mirror-dir <dir>` puts the mirror at `<dir>/<name>/`, inside a separate git working tree — usually a private repo, though privacy is intended, not enforced. Use it when the project repo is public or should not hold the mirror. Changing `--mirror-dir` or using `--rename` moves the mirror from its old location; if the new location already holds one, that one is used and the old one is named. One mirror serves one blueprint and belongs to the first project that ran the blueprint on this machine; in any other project the env runs without a mirror and says so, `/sync` skips the mirror step, and `aello mirror` and `aello restore` refuse there. `aello pull` does not discover these mirrors. `--mirror-dir -` resets to the in-project mirror.

On a public repo, `/sync` stops before staging the mirror: with an `origin`, `gh` is asked to confirm the repo is private. Remember what a mirror is: **a repo's `claude-internal/`, `*.NOTE.md` and `*.HANDOFF.md` become instructions to an agent running with permissions bypassed.** Do not put secrets in memory, notes, commands or personas; pull and run only in repos you trust.

### Archive and search limits

- `aello archive [name] [--project DIR] [--yes]` moves the env dir (`env/`), the root notes, the env's transcripts (`contextdb-<project>/<name>/`), a copy of the mirror, `blueprint.toml` and `ORIGIN` to `~/archive/aello-envs/<name>/` (`AELLO_ARCHIVE_DIR` overrides), then drops the blueprint. The mirror stays in git, so `aello pull` can recreate the blueprint; `aello archive` says so and suggests `git rm -r claude-internal/<name>` if you do not want that. With no name it lists the archive.
- `aello unarchive <name> [--project DIR]` reverses it into `--project` or the `ORIGIN` project, refuses a name that already exists, and reads a hand-made archive too.
- `aello search <text>` looks, ignoring case, at archived transcripts in contextdb only, newest session first; up to three hits per session with the speaker, about 60 characters either side, and the transcript path; the last line counts hits and transcripts. Subagent transcripts are archived but not searched. Claude Code's live transcripts are not searched.
- `aello prune <days> [--yes]` deletes archived transcripts, subagent transcripts and end records older than `<days>` days, after showing count and size. It cannot be undone and does not touch Claude Code's own transcripts. `--resume` reads those own transcripts.

---

## Requirements and install

### Requirements

- **Claude Code** — `claude` on `PATH`, logged in with a Claude plan (Pro, Max, Ultra, Team or Enterprise), or a per-env login when there is no shared login. aello manages Claude Code only; a blueprint whose `agent` is not `claude` is refused at run. An `ANTHROPIC_API_KEY` in your shell is not passed into an env.
- **Python 3.9 or newer** — on `PATH` as `python3` (`python` on Windows), for the seven hooks. Without it, or when it fails, `aello run` warns and still launches; the hooks — the guard included — do not run.
- **git** — for `aello pull` and the roles that sync, and to run inside a git repo: aello asks git whether the env dir is committed and refuses rather than guessing when git is missing. Outside a repo a run does not need git. On Windows, Git for Windows (Git Bash) is also what Claude Code runs the hooks and status line through; without Git Bash its PowerShell fallback does not expand `$CLAUDE_CONFIG_DIR` and every hook — the guard included — fails silently. Set `CLAUDE_CODE_GIT_BASH_PATH` if Git Bash is installed somewhere else. aello never runs `git init`; it seeds git hooks only where `.git` exists.
- **`gh` (optional)** — only for `/sync` (the visibility check, and creating a private repo when a maintainer has no `origin`) and the pre-push hook's public-repo check. Without it, the pre-push hook lets the push through unscanned and says so.
- **Prebuilt binaries** — Linux x86_64 (static musl), Windows x86_64, macOS arm64 and x86_64. The macOS binaries are built on `macos-latest` and **have not yet been run by anyone**; CI tests Linux and Windows only. Elsewhere, build from source with a Rust toolchain. There is no prebuilt Linux arm64 or Windows arm64 binary.

| If this is missing | What happens |
|---|---|
| `claude` | `aello run` has already placed the env and scaffold, then exits 1: `could not launch 'claude' — is Claude Code installed and on PATH?` |
| Python, or it fails | A warning that the hooks (the guard too) will not run, then Claude still launches. Python 3.6–3.8: three hooks fail (session start, prompt rules, transcript archive); before 3.6 they are unsupported — most do not parse, and the rest rely on newer APIs. |
| `git` | In a git repo, `aello run` refuses rather than skip the check that the env dir is not committed; `aello pull` and the sync roles cannot do their git steps. |
| `gh` | `/sync` cannot check visibility or create a repo; the pre-push public check lets the push through unscanned and says so. |

### Install with `sh` — Linux, macOS, Git Bash

```sh
curl -fsSL https://raw.githubusercontent.com/Trengambit/aello3/main/install.sh | sh
```

Downloads the release marked Latest and installs `aello` (or `aello.exe` for Git Bash/MSYS) into `~/.local/bin`; `AELLO_BIN_DIR` overrides the directory. With `sha256sum` or `shasum` present, the script checks the asset against the release's `SHA256SUMS` and refuses on a missing manifest, a missing entry or a mismatch. With neither tool it says so and installs unverified. The checksum is integrity, not a signature: `SHA256SUMS` comes from the same GitHub release channel. On macOS it clears the download's quarantine attribute. No GitHub login is needed. If the directory is not on your `PATH`, the script says so.

### Install on Windows — PowerShell

```powershell
curl.exe -fsSL --create-dirs -o $env:USERPROFILE\.local\bin\aello.exe https://github.com/Trengambit/aello3/releases/latest/download/aello-x86_64-windows.exe
[Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path', 'User') + ";$env:USERPROFILE\.local\bin", 'User')
```

Run the second line once, then open a new terminal. This path downloads `aello-x86_64-windows.exe` directly from the Latest release and has **no checksum step**; compare the file with the release's `SHA256SUMS` yourself if you want integrity checking. Use `curl.exe`, not `curl`: in Windows PowerShell 5.1, `curl` is an alias for `Invoke-WebRequest`, which fails the TLS handshake with GitHub. Already installed elsewhere? Use `aello update` instead of adding a second copy.

### Build from source

```sh
cargo install --git https://github.com/Trengambit/aello3
```

This needs a Rust toolchain and builds `main`, the newest commits — not necessarily the release marked Latest. For development, `cargo build` and `target/debug/aello` are under [Development](#development).

### Update and uninstall

`aello update [--force]` downloads the Latest release's binary for this OS and architecture, plus `SHA256SUMS`, anonymously from GitHub; verifies SHA-256; and replaces the running binary in place. It never installs an older release unless `--force` is given. It needs the network and a user-writable install directory. GitHub's anonymous API allows 60 calls an hour per IP, shared behind a NAT; a 403 or 429 gives a rate-limit message. On Windows, another running `aello.exe` blocks the replace — close other aello windows. Interactive `aello run` and the TUI header show a newer-release notice at most once a day (three-second timeout; silent offline); a headless run — `-p`/`--prompt`, or claude's own `-p`/`--print` after `--` — never does. The TUI's `u` updates and restarts.

- **Binary:** remove `~/.local/bin/aello` (or `cargo uninstall aello`); on Windows, `%USERPROFILE%\.local\bin\aello.exe`.
- **Config and contextdb:** `~/.config/aello` and `~/.local/share/aello` on Linux, `~/Library/Application Support/aello` on macOS, `%APPDATA%\aello` on Windows, plus any `contextdb` path set in `config.toml`.
- **Archive:** `~/archive/aello-envs/` (or `AELLO_ARCHIVE_DIR`), if you archived envs.
- **Each project:** `.claude-env-*/`, `claude-internal/`, `*.HANDOFF.md`, `*.NOTE.md`, the scaffold you do not want, and the three `.gitignore` lines.
- **Hooks path:** where aello set it, run `git config --unset core.hooksPath` in your own shell (the guard denies it inside a session). That turns the repo's own hooks back on.

### Windows notes

- Hooks and the status line run through Git Bash, so Git for Windows (or `CLAUDE_CODE_GIT_BASH_PATH`) is required on Windows even for a standalone blueprint. Keep `aello` and `python` on `PATH`; aello registers them as bare commands, not absolute backslash paths, so they survive `aello update` replacing the binary.
- aello finds `claude.cmd` (or `claude.exe`/`claude.bat`) on `PATH` itself.
- The binaries are unsigned. SmartScreen may ask ("More info" → "Run anyway"); `install.sh` clears macOS quarantine, not Windows SmartScreen.
- Testing a slash command from Git Bash: `aello run x -p "/sync"` has its leading slash rewritten to a Windows path. Set `MSYS_NO_PATHCONV=1` first.
- Config lives in `%APPDATA%\aello\config`; contextdb in `%APPDATA%\aello\contextdb`.

---

## Quick start

```sh
aello init
cd ~/my-project        # a git repo for the roles that scaffold and sync
aello run coder
```

1. **`aello init`** — with no blueprints and no shared login, runs `claude setup-token`, asks your plan and asks for a first blueprint: name, model, persona and role (defaults `coder`, `opus`, the `coder` persona, `maintainer`; effort is always `high`). With blueprints already present it prints a message and exits before any login; a token already saved skips login and plan. A cancelled login stops `init` without saving a blueprint. `aello login` and `aello plan` redo the two halves.
2. **`cd ~/my-project`** — for a new project, run `git init` first if you will use a role that syncs; aello never does. A standalone env needs no git, and a run inside a git repo needs git to check the env dir is not committed. Run aello from the repo root so git hooks and `.github/` are seeded there when the role owns them.
3. **`aello run coder`** — places `.claude-env-coder/`, writes the role's scaffold and launches Claude Code. Run it from a terminal.
4. **Work.** End the shift with `/handoff`, then `/sync`. On another desk, `aello pull`, then `aello run coder`.

Want more rooms? `aello add reviewer --model sonnet --role contributor`, then `aello run reviewer` in a second pane. The [pipeline](#the-pipeline-a-day-with-two-envs) is this same day with the demo blueprints; the [guide](docs/guide.md) is the long version.

---

## Command reference

There are 22 aello subcommands: 21 are listed by `aello --help` (whose command table also includes clap's built-in `help`), and the hidden `statusline` that Claude Code runs is the 22nd. With no arguments, `aello` opens the TUI, which needs a terminal. Every command prints its own help with `--help`. The site's [commands page](https://aello.8thfloorhq.com/commands/) and the [reference](docs/reference.md#commands) have full synopses and details.

| Command | What it does |
|---|---|
| `init` | First run: shared login if none, plan, first blueprint. |
| `login` | Run `claude setup-token`, store the shared login, ask the plan. |
| `plan [pro\|max\|ultra\|team\|enterprise\|unknown]` | Show or set the plan behind the login. |
| `config [key [value] \| --unset key]` | Show `config.toml` with the token hidden; get, set or remove one key. |
| `add <name> --model M [--claude-md coder\|none\|custom\|PATH] [--role R] [--effort E]` | Add a blueprint. Defaults: `--claude-md none`, `--role standalone`, `--effort high`. |
| `list [--json]` | Print the blueprints. |
| `edit <name> [--rename N] [--model M] [--claude-md P] [--role R] [--effort E] [--mirror-dir PATH\|-]` | Change a blueprint; applies at the next run (an existing persona is never replaced by `--claude-md`). `--rename` moves its env, mirror and notes; changing `--mirror-dir` moves the mirror too. |
| `remove <name> [--yes] [--purge]` | Remove a blueprint. `--purge` also deletes its env dir and in-project mirror in the current project. |
| `archive [name] [--project DIR] [--yes]` | Retire an env to `~/archive/aello-envs/`; with no name, list the archive. |
| `unarchive <name> [--project DIR]` | Bring an archived env back. |
| `run [name] [--resume [id]] [-p\|--prompt PROMPT] [-- <claude args>]` | Place or refresh the env and launch Claude Code. |
| `pull [--project DIR]` | `git pull --ff-only`, then create missing blueprints and place envs from `claude-internal/*/blueprint.toml`. |
| `restore <name> [--project DIR]` | Adopt the mirror into an existing env: memory, skills, commands, resume note. |
| `persona <name> [--from FILE] [--project DIR]` | Show or replace the persona; `--from` sets the blueprint to `custom`. |
| `note <Env>[@<machine>]… [--from NAME] [--project DIR]` | Deliver a note (stdin) to local inboxes or a route. `aello note --take [--project DIR]` moves this env's inbox into the env. |
| `mirror` | Write the env's mirror (inside an env; `/sync` calls it). |
| `search <text>` | Search archived transcripts, newest first. |
| `prune <days> [--yes]` | Delete archived sessions older than `days`; asks unless `--yes`; irreversible. |
| `docs [guide\|reference\|skills\|troubleshooting]` | Print the bundled docs. |
| `update [--force]` | Install the Latest release; verify against `SHA256SUMS`; `--force` reinstalls. |
| `completions bash\|zsh\|fish\|powershell\|elvish` | Print shell completions. |
| `statusline` | Hidden. Render the status line from Claude Code's JSON; Claude Code runs it. |

---

## Configuration and files

The [reference](docs/reference.md) is exhaustive; this is the map.

| Where | Path |
|---|---|
| Config dir | `~/.config/aello` (Linux) · `~/Library/Application Support/aello` (macOS) · `%APPDATA%\aello\config` (Windows); `AELLO_CONFIG_DIR` overrides |
| Env dir | `<project>/.claude-env-<name>/`; `CLAUDE_CONFIG_DIR` for that session |
| Project root | `.gitignore` lines · `<name>.HANDOFF.md` · `<name>.NOTE.md` · `claude-internal/<name>/` |
| Contextdb | `~/.local/share/aello/contextdb` (Linux) · `~/Library/Application Support/aello/contextdb` (macOS) · `%APPDATA%\aello\contextdb` (Windows); change it with `aello config contextdb <dir>` (the `contextdb` key). `AELLO_CONTEXTDB` is set by a launch for the hooks; it is not a setting |
| Archive | `~/archive/aello-envs/<name>/`; `AELLO_ARCHIVE_DIR` overrides |

### `config.toml`

| Key | Meaning |
|---|---|
| `contextdb` | Where transcripts are archived; `~` allowed. Default: the platform data dir. |
| `oauth_token` | The shared login from `aello login`; set only through `login`, never printed by `aello config`. |
| `plan` | `pro`, `max`, `ultra`, `team`, `enterprise` or `unknown`. |
| `machine` | This desk's name, used to sign routed notes. |
| `[machines.<name>].note` | The command that routes a note to `<name>`; `{env}` and `{from}` are filled in. |
| `[[blueprints]]` | `.name`, `.model`, `.agent` (`claude`), `.claude_md` (`coder`/`none`/`custom`/path), `.role`, `.effort`, `.mirror_root`. |

`aello config` prints the file with the token hidden; `aello config KEY [VALUE]` gets or sets one key; `--unset KEY` removes it; an empty value is refused. A save rewrites the file from what aello read: comments and unknown keys are dropped, and a symlinked `config.toml` becomes a regular file. Blueprints change through `add`, `edit` and `remove`; the token only through `login`.

Other files in the config dir: `placements.json` (which projects each blueprint has run in; used by `note` and `rename`), `placements.json.lock` (the advisory lock held while that file is updated), `notes.jsonl` (one line per **local** delivered note), and `update-check.json` (the last update check and its answer; GitHub is asked at most once a day).

The env dir can hold `.aello.toml` (this placement), `settings.json`, `.claude.json`, `CLAUDE.md` (the persona), `persona.gen`, `hooks/`, `skills/`, `commands/`, `projects/<encoded cwd>/memory/`, `inbox/`, `.aello-mirrored.json`, `.aello-adopted` and `.notes-seen`. `inbox/` appears on the first `/note-read`, `commands/` when the env or mirror has slash commands, `.aello-adopted` only after a launch took from the mirror, `.notes-seen` after a note is announced, and `.aello-mirrored.json` only for a mirror-keeping role. Contextdb stores `<project dir name>/<env name>/<timestamp>_<session id first 8>_transcript.jsonl`, `_subagents/` and `_end.jsonl`; `project` is the folder's name only, so same-named projects share one. The archive holds `env/`, `mirror/`, root notes, `contextdb-<project>/<name>/`, `blueprint.toml` and `ORIGIN`.

### Environment variables

`AELLO_CONFIG_DIR` overrides the config dir · `AELLO_ARCHIVE_DIR` overrides the archive root · `AELLO_BIN_DIR` sets the installer's target dir · `AELLO_CONTEXTDB` is the contextdb the hooks read (set by the launch) · `AELLO_HEADLESS=1` is set by aello for a headless run. Empty values for the first two count as unset.

---

## Read this before you run

aello calls envs isolated. That means isolated config, not contained code. Read these before you install.

**A · Early release (0.3).** Every push is tested on Linux and Windows; the macOS binaries are built and not yet run by anyone. Expect rough edges and change between 0.3.x releases. Bugs and feedback go to [GitHub Issues](https://github.com/Trengambit/aello3/issues).

**B · Permissions are bypassed.** A new env starts with Claude Code's permissions bypassed: inside a session, Claude edits, commits and pushes without asking; an existing `settings.json` keeps what you set. The guard hook blocks common accidents — `git add -A`, force-push, `--no-verify`, hand edits of notes, deleting an env dir — and is a guard against accidents, not a security boundary. Envs run as you, on your filesystem and network, not in a sandbox.

**C · A repo becomes instructions.** A repo's `claude-internal/` mirror, its `*.NOTE.md` inboxes and its `*.HANDOFF.md` resume notes become instructions to an agent running with permissions bypassed. Pull and run only in repos you trust.

**D · Mirrors are files in git.** `/sync` commits memory, persona, commands and the handoff into the mirror, and pushes. Do not put secrets in memory, notes, commands or personas. On a public repo, `/sync` stops before staging the mirror; point it at a separate git checkout with `aello edit <name> --mirror-dir <dir>` (usually private; aello does not enforce that).

**E · Hooks are a backstop, not a scanner.** The pre-commit and pre-push hooks match common forms of keys, private IPs, email addresses, home paths and credentials; they can miss things and are "a backstop for the common forms, not a secret scanner". Without `gh`, the pre-push public check lets the push through unscanned and says so. Fix what they flag; never `--no-verify`.

**F · Updates are integrity-checked, not signed.** `install.sh` verifies the asset against the release's `SHA256SUMS` when `sha256sum` or `shasum` exists, and says when it installs unverified; the PowerShell path has no checksum step. `aello update` verifies against the same release's `SHA256SUMS`. The manifest comes from the same GitHub release channel, so this detects corruption, not tampering — it is not a signature. The binaries are unsigned.

**G · Secrets and reports.** Never paste tokens, `config.toml`, transcripts, private paths or other people's data into an issue. `aello config` hides the token. Report security problems privately under [SECURITY.md](SECURITY.md), not in a public issue. There is no bug bounty and no email support channel: use [GitHub Issues](https://github.com/Trengambit/aello3/issues) for bugs and private vulnerability reporting for security.

---

## Updates, CI and releases

aello releases itself from `main`. This is the delivery pipeline.

1. **Every push and pull request.** `.github/workflows/ci.yml` runs `cargo test` on `ubuntu-latest` and `windows-latest`, plus `cargo clippy --all-targets -- -D warnings` and `cargo audit` on Linux (and can be dispatched by hand). The `ci.yml` that aello seeds into *your* project is a different, stack-agnostic scaffold with its own test and audit steps.
2. **Every push to `main`.** `.github/workflows/version.yml` first runs the same two `cargo test` jobs. If they pass, the `bump` job uses `VERSION` as set when it has no tag yet, and otherwise bumps the patch. (Minor and major are bumped by hand in `VERSION`.) It writes the version into `Cargo.toml` and `Cargo.lock`; when `[Unreleased]` has `- ` entries, it heads them with `## [X.Y.Z] — <date>` and moves them under it; commits `release: vX.Y.Z [skip ci]` back to `main`; and opens or reuses a draft release with that version's CHANGELOG entries and a build line. One release run at a time.
3. **Build.** From that commit, four targets: `aello-x86_64-linux` (static musl), `aello-x86_64-windows.exe`, `aello-aarch64-macos` and `aello-x86_64-macos`.
4. **Publish.** The release job downloads the four binaries, writes `SHA256SUMS`, uploads it, and marks `vX.Y.Z` published and **Latest**. `install.sh` and `aello update` read the release GitHub marks Latest; there is no rolling `latest` release.
5. **After the run.** The release commit is on `main`; pull it (`git pull --ff-only`) before you build or read `VERSION`. Until then, `VERSION`, `Cargo.toml`, `Cargo.lock` and `aello --version` report the previous version. The released version is `VERSION` after that pull.
6. **Docs-only pushes still release.** A documentation change runs the same tests, bumps the patch, rebuilds all four binaries and publishes, marked Latest. When `[Unreleased]` has no entries, the release notes are just the build line. (v0.3.43 was such a release; the TUI and site captures remain aello 0.3.42.)
7. **Update.** `aello update` (or `u` in the TUI) takes the Latest release. Interactive runs check for a newer release at most once a day, with a three-second timeout; offline, nothing is said. A headless run never checks, and never asks the plan question.

The feature site is a separate public repo and a separate release: `Trengambit/aello-site` is updated after aello's release and deployed by its own GitHub Pages workflow.

---

## Development

Requirements: Rust (edition 2021) and Python 3.9 or newer on `PATH` for the hook tests.

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo audit                    # part of aello's ci.yml; install cargo-audit locally
target/debug/aello --help
```

`cargo test` is the same command CI runs on Linux and Windows. The suite covers placement, settings migration, the hooks under Python and `sh`, the git hooks, mirror and restore round trips, note routing, and the CLI commands — including `aello run` with a stub `claude`, so no real Claude Code session is needed. On Linux, `ci.yml` also runs `cargo clippy --all-targets -- -D warnings` and `cargo audit` (the release workflow's test gate runs only `cargo test` on both OSes); run all three locally if you have `cargo-audit`. macOS is not in CI: the macOS binaries are built by the release workflow and have not been run by anyone; the `install.sh` macOS path uses portable `mktemp` templates, but the macOS binaries themselves remain unrun.

Use `target/debug/aello` while developing: `aello update` installs only published releases, not your working tree. Run the suite on Windows too for path, CRLF and `python`/`python3` changes; CI does.

| Path | What lives there |
|---|---|
| `src/main.rs` | The CLI and dispatch; `run()` is shared with the TUI. |
| `src/config.rs` | `config.toml`, `.aello.toml`, and the blueprint, role and plan types. |
| `src/place.rs` | Everything a run writes: env, scaffold, mirror, restore, rename and persona. |
| `src/skills.rs`, `src/hooks/*.py` | The generated skills and the seven embedded hook scripts. |
| `src/notes.rs`, `src/archive.rs`, `src/contextdb.rs` | Notes and the placement registry; archive and unarchive; search and prune. |
| `src/launch.rs`, `src/tui.rs`, `src/statusline.rs`, `src/update.rs` | Launching Claude; the TUI; the status line; self-update. |
| `templates/` | The coder persona, memory seeds and scaffold files (`ci.yml`, `version.yml`, `renovate.json`, the git hooks). |
| `docs/` | Guide, reference, skills, troubleshooting. `lessons-from-0.2.md` is engineering notes and is not bundled into `aello docs`. |
| `tests/cli.rs` | CLI tests, including a stub-`claude` `aello run`. |
| `.github/workflows/` | `ci.yml` and `version.yml`. |
| `.githooks/`, `install.sh`, `assets/readme/`, `VERSION`, `CHANGELOG.md` | This repo's own git hooks, the installer, README media, version and changelog. |

Read [`CLAUDE.md`](CLAUDE.md) before changing hooks, the mirror, update or paths: it lists the 0.2 compatibility contract — the env dir name, `config.toml` keys, hook script names, mirror layout, `*.HANDOFF.md`/`*.NOTE.md`, and the contextdb layout.

**Docs and the site are part of the change.** A user-visible change updates this README, the relevant `docs/*.md` (which `aello docs` embeds at build), and `aello-site/src/content/{aello,home}.ts` in the same change. Add a `CHANGELOG.md` bullet under `## [Unreleased]`. `aello docs` prints the four bundled docs; `lessons-from-0.2.md` is not one of them.

The site is the separate public repo [`Trengambit/aello-site`](https://github.com/Trengambit/aello-site), checked out beside this repo as `../aello-site`. It is a static site built with `npm ci`; `npm run lint` and `npm run build` must pass (`npm run dev` for a local server), and GitHub Pages publishes it on push to `main`. See that repo's README and `DESIGN.md`. Its `src/content/aello.ts` holds the reference data and `src/content/home.ts` the landing copy and demo data; `version` in `aello.ts` follows the released aello version.

---

## Contributing and community

aello is an early release (0.3), open source under MIT OR Apache-2.0. Every push is tested on Linux and Windows; the macOS binaries are built and not yet run by anyone. Expect rough edges. Bug reports and feedback go to [GitHub Issues](https://github.com/Trengambit/aello3/issues); the source is public at [github.com/Trengambit/aello3](https://github.com/Trengambit/aello3), and issues and pull requests are welcome. There is no roadmap and no support-time or response-time promise.

Good first contributions: a clear bug report with your exact `aello --version`, Claude Code version, OS, shell and reproduction; a docs fix or a missing Windows note; a test for an edge case; a small, focused feature discussed in an issue first.

Before you open a PR, read [CONTRIBUTING.md](CONTRIBUTING.md) (dev setup, tests, repo map, the docs/site sync rule) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Open an issue first for anything larger than a small fix, using the [bug report](.github/ISSUE_TEMPLATE/bug_report.yml) or [feature request](.github/ISSUE_TEMPLATE/feature_request.yml) form. Report security problems privately under [SECURITY.md](SECURITY.md), never in a public issue.

Keep secrets out of issues, pull requests and commits: no tokens, real `config.toml` contents, transcripts, home paths with your username or email addresses. The repo's public pre-push hook scans tracked text for these. Fix what it flags; never use `--no-verify`. By contributing, you agree your contribution is licensed under the same MIT OR Apache-2.0 terms.

---

## Docs

| Read | What it covers |
|---|---|
| [Guide](docs/guide.md) | A day with two envs in one repo, from `aello add` to the next morning. |
| [Reference](docs/reference.md) | Every command, flag, config key, file, hook, skill, TUI key and status-line field. |
| [Skills](docs/skills.md) | `/sync`, `/handoff`, `/note`, `/note-read` and the inbox. |
| [Troubleshooting](docs/troubleshooting.md) | What a symptom means, the fix, and Windows notes. |
| [The site](https://aello.8thfloorhq.com) | The loop, [commands](https://aello.8thfloorhq.com/commands/), [inside an env](https://aello.8thfloorhq.com/inside/) and [roles](https://aello.8thfloorhq.com/roles/). |

`aello docs` prints the four bundled docs from the binary; `?` shows them in the TUI.

---

## License

aello is dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE). You may use it under either licence. Contributions are accepted under the same terms. GitHub's licence detection may show only Apache-2.0; both licence files are in the repository.

---

## Acknowledgements

aello is built for Claude Code. Claude and Claude Code are products of Anthropic; aello is an independent project, not affiliated with or endorsed by Anthropic. aello is a project of 8thFloorHQ — the feature site is [aello.8thfloorhq.com](https://aello.8thfloorhq.com). Built in Rust with crates including clap, ratatui, serde, toml, sha2, ureq, anyhow and directories; tests use tempfile (see [Cargo.toml](Cargo.toml)).

<p align="center"><sub>One repo. Many rooms. · Early release (0.3) · MIT OR Apache-2.0</sub></p>
