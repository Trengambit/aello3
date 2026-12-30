# Contributing to aello

Thanks for taking a look at aello. It is a Rust CLI for Claude Code — an early
release (0.3), open source under MIT OR Apache-2.0. Bug reports, docs fixes,
tests and focused pull requests are welcome.

aello is an early release: expect rough edges and behaviour that can change
between 0.3.x releases. The [CHANGELOG](CHANGELOG.md) records what changed.
There is no roadmap and no promised response time; a clear, reproducible report
is the most useful thing you can send.

## Ground rules

- **Licence.** aello is dual-licensed under [MIT](LICENSE-MIT) OR
  [Apache-2.0](LICENSE-APACHE). By opening a pull request you agree that your
  contribution is licensed under those same terms. No separate CLA is required.
- **Code of Conduct.** Participation in this project — issues, pull requests,
  reviews and other project spaces — is governed by
  [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Be respectful. Report conduct
  problems privately: see the Code of Conduct for the GitHub-only channels.
- **Security.** Do not open a public issue for a security problem. Follow
  [SECURITY.md](SECURITY.md): use GitHub's private vulnerability reporting on
  this repository, or contact the maintainer through GitHub if that is not
  available. There is no security email address.
- **No secrets or personal data, ever.** Never commit or paste tokens, a real
  `config.toml`, an `oauth_token`, `.claude-env-*` contents, `claude-internal/`
  mirrors, transcripts, notes, `.env` files, logs with private paths, or other
  people's data. Use a throwaway config dir and a demo project when you need to
  reproduce something.
- **No email addresses in tracked text.** This is a hard rule in aello's own
  repo: the public-repo pre-push hook scans the tree at each commit being
  pushed — tracked files other than `.githooks`, `package-lock.json` and
  `*.lock` — and blocks email literals there, including docs and examples. Link to GitHub
  Issues, GitHub private vulnerability reporting and the maintainer's GitHub
  profile instead. The hook allowlists placeholders and `.local` addresses
  (the git identity aello writes for an env is one of those); real contact
  addresses are not allowed. Fix the text; never use `--no-verify` to get
  around the hook.
- **Open an issue first** for anything larger than a small fix — a new command
  or flag, a change to hooks, the mirror, config keys, the installer, the
  release workflow or the 0.2 compatibility contract. Use the
  [bug report](.github/ISSUE_TEMPLATE/bug_report.yml) or
  [feature request](.github/ISSUE_TEMPLATE/feature_request.yml) form. Small
  docs and test fixes can go straight to a PR.
- **One topic per PR.** Keep changes focused and explain the why. Be
  constructive in review; critique code and ideas, not people.

## Before you start

Read [`CLAUDE.md`](CLAUDE.md). It lists the 0.2 compatibility contract — the
env dir name, `config.toml` keys, hook script names, mirror layout,
`<name>.HANDOFF.md`/`<name>.NOTE.md` and the contextdb layout — and the rules
for not clobbering user state. Read
[`docs/lessons-from-0.2.md`](docs/lessons-from-0.2.md) before changing hooks,
the mirror, update or anything path- or Windows-sensitive.

A few things are deliberate and should stay that way:

- **Isolation is config isolation, not a sandbox.** aello creates each env with
  Claude Code's permissions bypassed. Do not describe it as a sandbox, a
  security boundary, a separate user, or safe for untrusted repos.
- **The guard is a guard against accidents, not a security boundary.** The
  pre-commit and pre-push hooks are backstops for common forms, not secret
  scanners. Keep their messages honest.
- **macOS binaries are built and not yet run by anyone.** CI tests Linux and
  Windows only. Do not claim macOS is tested.
- **Updates are integrity-checked against `SHA256SUMS`, not signed.** The
  checksum comes from the same release channel as the binary.
- **The user's files win.** Persona, memory and user keys in `settings.json`
  are kept; only aello's own hook groups are removed; a file that does not
  parse is left alone. Unedited seed notes are updated; edits are kept.

## Local development

Requirements: a Rust toolchain (edition 2021) and Python 3.9 or newer on
`PATH` as `python3` (`python` on Windows) for the hook tests. Git is needed
for the tests that exercise git hooks and mirrors.

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo audit                    # part of aello's ci.yml; install cargo-audit locally
target/debug/aello --help
```

- **`cargo test`** is the same command CI runs, on Linux (`ubuntu-latest`) and
  Windows (`windows-latest`). The suite includes unit tests and
  [`tests/cli.rs`](tests/cli.rs): the place, settings migration, hooks run
  under Python and `sh`, the git hooks, mirror and restore round trips, note
  routing, and the CLI commands — including `aello run` with a stub `claude`.
  You do not need Claude Code, a Claude plan or a login to run the tests.
- **Windows:** run `cargo test` there for any path, CRLF or `python`/`python3`
  change. CI runs the suite on `windows-latest`, and those are the differences
  that only Windows finds.
- **macOS is not in CI.** The macOS binaries are built by the release workflow
  and have not been run by anyone. A report that only reproduces on macOS is
  welcome, but CI cannot confirm it.
- **`cargo clippy --all-targets -- -D warnings`** is the lint gate expected of
  changes, and `ci.yml` runs it on Linux for every push and pull request.
- **`cargo audit`** is also part of `ci.yml`, on Linux. The release gate in
  `version.yml` runs only `cargo test` (Linux and Windows); run all three
  locally, installing `cargo-audit` if needed. (The `ci.yml` that aello seeds
  into users' projects is a different workflow and does its own audits.)
- **`target/debug/aello`** is what you should run while developing. `aello
  update` installs only published releases, never your working tree.
- **Tests:** add or update a test for behaviour you change. Unit tests sit
  beside the code in `src/`; CLI-level tests are in `tests/cli.rs`. If you
  change a hook script, exercise it under Python (and `sh` where relevant); if
  you change a git hook, exercise it under `sh`. Use temporary directories,
  temporary config dirs and a stub `claude`; never a real `~/.config/aello`, a
  real project or a real Claude login.

## Repository map

| Path | What lives there |
|---|---|
| `src/main.rs` | The CLI and dispatch; `run()` is shared with the TUI. |
| `src/config.rs` | `config.toml`, `.aello.toml`, and the blueprint, role and plan types. |
| `src/place.rs` | Everything a run writes: env, scaffold, mirror, restore, rename and persona. |
| `src/skills.rs`, `src/hooks/*.py` | The generated skill texts and the seven embedded hook scripts. |
| `src/notes.rs`, `src/archive.rs`, `src/contextdb.rs` | Notes and the placement registry; archive and unarchive; search and prune. |
| `src/launch.rs`, `src/tui.rs`, `src/statusline.rs`, `src/update.rs` | Launching Claude; the TUI; the status line; self-update. |
| `templates/` | The coder persona, memory seeds and scaffold files (`ci.yml`, `version.yml`, `renovate.json`, the git hooks). |
| `docs/` | Guide, reference, skills and troubleshooting. `lessons-from-0.2.md` is engineering notes and is not bundled into `aello docs`. |
| `tests/cli.rs` | CLI tests, including a stub-`claude` `aello run`. |
| `.github/workflows/` | `ci.yml` (tests on Linux and Windows) and `version.yml` (the release). |
| `.github/ISSUE_TEMPLATE/`, `.github/pull_request_template.md` | The issue forms and PR template. |
| `.githooks/` | This repo's own copies of the pre-commit and pre-push hooks. |
| `install.sh`, `VERSION`, `CHANGELOG.md`, `README.md`, `CLAUDE.md` | The installer, version, changelog, front door and repo instructions. |
| `assets/readme/` | README media. If the interface changes, recapture and keep the version note current. |

The feature site is a separate public repo,
[`Trengambit/aello-site`](https://github.com/Trengambit/aello-site), checked
out beside this one as `../aello-site`. It is a doc: the content lives in
`src/content/aello.ts` (reference data) and `src/content/home.ts` (landing
copy and demo data), and is published at
[aello.8thfloorhq.com](https://aello.8thfloorhq.com).

## Docs, the site and the changelog

A user-visible change is not finished until the public copy matches it.

- **README and `docs/`.** Update `README.md` and the relevant `docs/*.md` in
  the same change. `aello docs` prints the four bundled docs (`guide`,
  `reference`, `skills`, `troubleshooting`); `lessons-from-0.2.md` is not one
  of them.
- **The site is the same kind of doc.** When a change alters a command, flag,
  role, hook, skill, setting or status-line field, update
`aello-site/src/content/{aello,home}.ts` in a matching change. If you cannot open
the site PR, say so in the aello PR so the gap is not missed. The site's
`version` follows the released aello version — do not set it to an
unreleased number. In the site repo, `npm run lint` and `npm run build` must
pass.
- **CHANGELOG.** Add a bullet under `## [Unreleased]` in
  [`CHANGELOG.md`](CHANGELOG.md) for user-visible changes. The release workflow
  uses those bullets as the release notes. When `[Unreleased]` has no
  entries, the published notes are just the build line.
- **README media.** Screenshots and the hero GIF come from the demo config
  (`coder`, `reviewer`, `docs`, `scout`) and are labelled "Captured on aello
  X.Y.Z". Session titles are seeded; say so. If the TUI or CLI output changes,
  recapture and update the caption and version note. Never invent output.
- **Do not hand-edit `VERSION`, the package version in `Cargo.toml`, or
  `Cargo.lock`'s `aello` version** in a normal PR: the release workflow bumps
  the patch and writes those files after merge. Bump minor or major by hand in
  `VERSION` only when that is the intent.

## Pull requests

1. Keep it focused — one topic per PR. Fill in the pull request template, link
   the issue if there is one, and describe what changed and why.
2. Run `cargo test` and `cargo clippy --all-targets -- -D warnings`; run
   `target/debug/aello` for a manual check where it helps. Say what you ran and
   what you could not run.
3. Add or update tests where behaviour changed. Add or update docs, the site
   content and a CHANGELOG bullet where users will see the change.
4. For TUI, CLI or site changes, screenshots or a terminal capture are helpful.
   Label demo or sample data and seeded session titles; redact secrets and
   private paths.
5. Keep secrets, email addresses, home paths with a username and private IPs
   out of commits, tests, fixtures and screenshots. Fix what the pre-push hook
   flags; never use `--no-verify`.
6. By submitting a pull request you agree your contribution is licensed under
   MIT OR Apache-2.0.

PRs are reviewed by the maintainer when time allows. There is no response-time
or support promise, and no roadmap of planned features. For a larger change,
open an issue first so the approach can be agreed before you write a lot of
code. Be patient and constructive; a small, tested, well-described PR is
easier to review than a large one.

## Reporting security issues

Please do not open a public issue for a security problem. Follow
[SECURITY.md](SECURITY.md) — GitHub private vulnerability reporting is the
preferred channel. There is no bug-bounty program and no security email
address.
