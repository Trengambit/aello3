# aello

Isolated Claude Code environments, like Python venvs but for AI agents.

You define **blueprints** once: a name, a model, a persona and a role.
`aello run <name>` places one in the current project as `.claude-env-<name>/`,
a Claude Code config dir of its own, and launches Claude in it. Several agents
can work in the same repo without sharing config, and each one's commits are
authored as the blueprint.

Status: an early release (0.3). Every push is tested on Linux and Windows;
the macOS binaries are built and not yet run by anyone. Bugs and feedback:
https://github.com/Trengambit/aello3/issues

## Requirements

- Claude Code (`claude`), logged in with a Claude plan (Pro, Max, Ultra, Team
  or Enterprise). An `ANTHROPIC_API_KEY` in your shell is not passed to an env.
- `git`, for `aello pull` and the maintainer and contributor roles; the local
  role uses it only when the project has a `.git`.
- Python 3.9 or newer on PATH as `python3` (`python` on Windows): every hook
  runs under it, and `aello run` warns when it is missing.
- A prebuilt binary exists for Linux x86_64 (static, any distribution), macOS
  arm64 and x86_64, and Windows x86_64. Elsewhere, build from source.
- `gh` only for `/sync`, which checks each time that a repo holding the mirror
  is private and, for a maintainer's project with no `origin` yet, creates its
  GitHub repo; and for the pre-push hook's check of whether a remote is public.

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/Trengambit/aello3/main/install.sh | sh
# or: cargo install --git https://github.com/Trengambit/aello3
```

The script installs the release marked Latest into `~/.local/bin`
(`AELLO_BIN_DIR` overrides it), after checking it against the release's
`SHA256SUMS` with `sha256sum` or `shasum` (with neither on the machine it says
so and installs unverified). No GitHub login is needed.

On Windows, in PowerShell, into `%USERPROFILE%\.local\bin`:

```powershell
curl.exe -fsSL --create-dirs -o $env:USERPROFILE\.local\bin\aello.exe https://github.com/Trengambit/aello3/releases/latest/download/aello-x86_64-windows.exe
```

Add that folder to your PATH once, then open a new terminal:

```powershell
[Environment]::SetEnvironmentVariable('Path', [Environment]::GetEnvironmentVariable('Path', 'User') + ";$env:USERPROFILE\.local\bin", 'User')
```

Already installed somewhere else? Run `aello update` instead: it replaces the
binary where it is, where these lines would add a second copy beside it.

## First run

```sh
aello init
```

It runs `claude setup-token` for a login every env shares, asks which plan the
login is on, then asks for a first blueprint: name, model, persona, role.

The role decides what aello writes into a project. A maintainer, init's
default, gets `CHANGELOG.md`, `CLAUDE.md`, `README.md`, `docs/`, `VERSION`, a
workflow that bumps `VERSION` and heads the CHANGELOG on every push to main
(or master), CI, a Renovate config that merges
minor and patch updates itself, and git hooks; its first `/sync` creates a
private GitHub repo when there is no `origin`. A standalone blueprint writes
only three `.gitignore` lines. The [guide](docs/guide.md#morning-two-blueprints)
has every role. Every env runs Claude with permissions bypassed: it edits,
commits and pushes without asking, within the rules below. Then:

```sh
cd ~/my-project
aello run coder
```

For every role but standalone the project should be a git repo (`git init`
first for a new one): aello never creates one, and it seeds its git hooks only
where `.git` exists.

Claude starts in `~/my-project`, with `.claude-env-coder/` as its config dir.
Its first lines say it runs under aello. Work as usual. When you stop for the
day, type `/handoff` for a resume note, then `/sync` to update memory and
docs, mirror the env, commit and push. The next `aello run coder` in that project boots with the
resume note.

`aello` with no arguments opens the TUI: your blueprints, where each is placed,
notes waiting, and keys to run, resume, add, edit, archive, pull and update.
It needs a terminal; without one it says so and exits 1.

More blueprints: `aello add`, `aello list`, `aello edit <name>` (`--rename`
moves its env, mirror and notes in every project on this machine),
`aello remove <name>`.
`aello login` and `aello plan` redo the two halves of `aello init`.

## What every env gets

- Its own `settings.json`, hooks, skills and memory, isolated from every other
  env and from your personal Claude Code setup.
- The shared login, and the plan you named so Claude Code shows the right
  models and limits.
- Response rules on every prompt: be concise, no plans, no go-aheads (fixes,
  pushes, releases, deploys and notes are done, not asked about), end with a
  TL;DR plus numbered steps. Plan mode
  is blocked. Risky git commands are denied, and so is opening aello's
  `config.toml` by its path, a guard against accidents rather than a barrier:
  `aello config` shows and sets it with the token hidden.
- Four skills: `/handoff`, `/sync`, `/note`, `/note-read` (three for a
  standalone blueprint, which has no `/sync`).
- A resume note delivered at boot, and an inbox for notes from other envs that
  also alerts a session already running. `aello note <Env>@<machine>` reaches
  an env on another machine through a route you set with `aello config`.
- A tracked mirror, `claude-internal/<name>/`, that carries the env to another
  desk: `aello pull` there creates the blueprint and places the env.
  `/sync` writes it with `aello mirror`; `aello restore <name>` takes it back
  into an existing env after pulling another desk's work. A repo's
  `claude-internal/`, `*.NOTE.md` and `*.HANDOFF.md` become instructions to an
  agent running with permissions bypassed, so pull and run only in repos you
  trust. aello refuses an env dir the repo has committed, never writes
  through a symlinked resume note, inbox, mirror or scaffold file, and never
  reads through a symlinked mirror.
- `aello persona <name> --from <file>` replaces the persona with one the env
  has written; aello then leaves that file alone.
- Git hooks in the project: pre-commit refuses key material, and pre-push
  refuses a push to a public repo while the tree holds private IPs, email
  addresses, home paths or credentials. aello turns them on, by setting
  `core.hooksPath` to `.githooks` in the repo's `.git/config`, only where the
  repo has no git hooks of its own, and otherwise says how to.
- `aello archive <name>` retires an env with its notes and transcripts to
  `~/archive/aello-envs/`; `aello unarchive <name>` brings it back.
- `aello search <text>` finds what any past session of any env said, in the
  transcript archive; `aello prune <days>` trims that archive by age.
- A transcript archive under the platform data dir, and a status line: model,
  effort, context and plan limits.
- `aello update` installs the latest release; `aello run` and the TUI say when
  one is out. `aello completions <shell>` prints shell completions.

## Docs

`aello docs` prints them from the binary, `?` shows them in the TUI, or read
[docs/](docs/):

- [guide](docs/guide.md): a day with two envs, start to finish.
- [reference](docs/reference.md): every command, flag, config key, hook, TUI
  key, status line field and file location.
- [skills](docs/skills.md): the four skills and the inbox.
- [troubleshooting](docs/troubleshooting.md): what a symptom means and the fix,
  and Windows notes.

## Uninstall

- The binary: `~/.local/bin/aello` from the install line, or
  `cargo uninstall aello`.
- The config dir, which holds the shared login, and contextdb, the transcript
  archive: `~/.config/aello` and `~/.local/share/aello` on Linux,
  `~/Library/Application Support/aello` on macOS, `%APPDATA%\aello` on Windows,
  plus a `contextdb` set elsewhere in `config.toml`. The
  [reference](docs/reference.md#files-aello-writes) lists what is in them.
- `~/archive/aello-envs/` (or `AELLO_ARCHIVE_DIR`), if you archived envs.
- In each project: `.claude-env-*/`, `claude-internal/`, `*.HANDOFF.md`,
  `*.NOTE.md`, the scaffold files you do not want, and the `.gitignore` lines.
  Where aello set the hooks path, `git config --unset core.hooksPath`, run in
  your own shell (the guard denies it inside a session), turns the repo's
  own hooks back on.

## License

MIT OR Apache-2.0
