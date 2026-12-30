# aello3

Rewrite of aello 0.2.x. Rust CLI, binary `aello`. Public at https://github.com/Trengambit/aello3.

## Layout

- `src/main.rs`: CLI and commands. `run()` is shared with the TUI.
- `src/config.rs`: `config.toml` (`Config`, `Blueprint`, `Role`, `Plan`) and `.aello.toml` (`Instance`).
- `src/place.rs`: everything written into an env or project on `aello run`, plus mirror, restore, rename and persona.
- `src/skills.rs`: generated SKILL.md texts. `src/hooks/*.py`: the seven hook scripts, embedded and rewritten on every run.
- `src/notes.rs`: `aello note` (local inboxes and `[machines.*]` routes) and the placement registry (`<config dir>/placements.json`).
- `src/archive.rs`: `aello archive` and `unarchive` (`~/archive/aello-envs/<name>/`, or `AELLO_ARCHIVE_DIR`).
- `src/contextdb.rs`: `aello search` and `aello prune`, over the session archive the SessionEnd hook writes.
- `src/launch.rs`: the claude command line and env, and token capture. `src/tui.rs`, `src/statusline.rs`, `src/update.rs`, `src/docs.rs`, `src/util.rs`.
- `templates/`: the coder persona, the memory seeds (with the superseded texts an unedited copy is upgraded from), and the scaffold files (`templates/scaffold/`). `.githooks/` holds this repo's own copies of the scaffold's git hooks.
- `.github/workflows/`: `version.yml` (the release, below) and `ci.yml` (tests on Linux and Windows for every push and pull request). `install.sh`: the curl installer.
- `docs/lessons-from-0.2.md`: what 0.2 measured the hard way. Read it before changing hooks, the mirror, update, or anything path- or Windows-sensitive. Not bundled into `aello docs`.

## Rules

- **Compatibility with 0.2 is the contract.** The things below must not change. If a change is unavoidable, migrate it in `place::reconcile_settings` or `config::load_path`.
  - the `.claude-env-<name>` dir name and `.aello.toml`
  - the `config.toml` keys
  - the hook script names and their `$CLAUDE_CONFIG_DIR/hooks/<x>` commands
  - the mirror layout (`skills/ memory/ commands/ persona.CLAUDE.md handoff.md`; 0.3.6 adds `blueprint.toml`)
  - the `<name>.HANDOFF.md` and `<name>.NOTE.md` files at the project root
  - the contextdb layout
- Never clobber user state. Persona, memory and user keys in settings.json are kept. Only aello's own hook groups are ever removed. Unparseable files are left alone.
- A blueprint's effort reaches Claude as `--effort` at launch; `effortLevel` in `settings.json` stays for older Claude Code. `launch::headless` is the one predicate for a headless run — hooks, the plan question and the update notice all use it.
- `placements.json` read-modify-write goes through `notes::with_registry` (an `fs2` lock on `placements.json.lock`); the atomic rename alone loses concurrent placements. Inside a git work tree, `aello run` refuses when git cannot answer whether the env dir is committed — do not turn that back into fail-open.
- Releases: every push to main bumps VERSION, syncs it into Cargo.toml and Cargo.lock, heads the CHANGELOG's `## [Unreleased]` entries with that version, and publishes binaries (`.github/workflows/version.yml`).
- **The feature site is a doc.** Its source is the public repo Trengambit/aello-site, checked out beside this repo as `../aello-site`; the reference content is `src/content/aello.ts` and the landing copy and demo data are `src/content/home.ts`, served at https://aello.8thfloorhq.com. It lists every user-visible feature, command, role, hook, skill, status line field and setting. Every /sync updates it in the docs step, and `## Deploy` publishes it. It must never go stale.
- `cargo test` covers migration of a real 0.2 settings.json, the place, mirror and restore round trips, note routing, the hook scripts and git hooks run under python and sh, and the CLI commands in `tests/cli.rs` (`aello run` with a stub claude included). While working on aello itself, `cargo build` and run `target/debug/aello`: `aello update` installs only what a release published.

## Deploy

A push to main is the release: `.github/workflows/version.yml` bumps VERSION, Cargo.toml and Cargo.lock, heads the CHANGELOG's Unreleased entries with the version, commits that back to main as `release: vX.Y.Z [skip ci]` and publishes the binaries as release `vX.Y.Z`, marked Latest. There is no rolling `latest` release: install.sh and `aello update` read the one GitHub marks Latest. Release runs go one at a time. Nothing to run. Check: https://github.com/Trengambit/aello3/releases shows the new version as Latest within ~5 minutes. Then `git pull --ff-only` to take the release commit: until it is pulled, VERSION, Cargo.toml and Cargo.lock report the previous version and a `cargo build` is one patch behind the release. The released version is the one in VERSION after that pull. `aello update` installs it; in the TUI, `u` updates and restarts into the new version by itself.

Then the site, in `../aello-site`: set `version` in `src/content/aello.ts` to VERSION, run `npm run lint` and `npm run build` (they must pass), commit by explicit path and push. GitHub Pages publishes it, and the pre-push hook scans the tree first (`git config core.hooksPath` must print `.githooks` there). Check that https://aello.8thfloorhq.com shows the new version.
