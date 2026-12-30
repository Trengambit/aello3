# Security policy

## Supported versions

aello is an early release (0.3). Security fixes target the latest published
release and the latest commit on `main`; older 0.3.x releases are not
supported, and there is no LTS branch. The latest release is the one shown at
[Releases](https://github.com/Trengambit/aello3/releases/latest);
`aello --version` reports the running binary.

## Reporting a vulnerability

Please report security problems **privately** — not in a public issue, pull
request, review or other public thread.

1. **Preferred: GitHub private vulnerability reporting.** Open the repository's
   **Security** tab and choose **Report a vulnerability**, or use
   [this private report form](https://github.com/Trengambit/aello3/security/advisories/new).
   The report is visible only to you and the maintainer.
2. **If that option is not available:** contact the maintainer through GitHub.
   The maintainer's profile is
   [github.com/Trengambit](https://github.com/Trengambit). If no private
   contact method is listed there, open a minimal issue that says only that you
   have a security report and asks for a private channel. Do not put
   vulnerability details, reproduction steps, secrets or exploit code in a
   public issue.

There is no security email address for this project, and no email inbox is
monitored. Please use GitHub.

**What to include:** the output of `aello --version` (and the commit if you
built from source); your OS and architecture; how you installed aello
(`install.sh`, the PowerShell download, `cargo install --git`, or `aello
update`); the affected command, file or hook; reproduction steps; the impact
you believe it has; and a minimal proof of concept if it can be shared safely.
Redact tokens, `oauth_token`, real `config.toml` contents, transcripts, notes,
private paths and other people's data. Never send live credentials.

**What happens next:** the report is read by the maintainer. aello aims to
acknowledge reports, keep the discussion private while the issue is
investigated, and coordinate disclosure with the reporter once a fix or
mitigation is available. This is an early-release project with no bug-bounty
program and no guaranteed response or fix time. Please do not disclose the
issue publicly before a fix or a mutually agreed date.

## Scope

**In scope:** aello's CLI, TUI, config handling, installer (`install.sh`),
self-update (`aello update`), generated env files, hooks, skills and scaffold,
mirror / restore / pull / archive, notes and routing, search and prune, and the
feature site at [aello.8thfloorhq.com](https://aello.8thfloorhq.com) where the
problem is specific to aello's content or behaviour. Also in scope: a documented
refusal failing — for example, a path aello says it will not write through, a
committed env dir, or a public-repo mirror stage that should stop.

**Out of scope:**

- **The documented threat model.** Envs are created with Claude Code's
  permissions bypassed; isolation is config isolation, not a sandbox or an OS
  boundary; a repo's mirror, notes and handoff become instructions; the guard
  hook is a guard against accidents, not a boundary; the git hooks are
  backstops for common forms, not secret scanners. "The guard can be
  bypassed", "an agent with bypassed permissions can edit files", or "a repo's
  instructions can tell the agent to do something" are the design, not
  vulnerabilities. A specific promise that is not kept is in scope.
- **Claude Code and Anthropic.** Model behaviour, Claude Code permissions,
  account and plan handling, and anything in Anthropic's software are for
  Anthropic. aello is an independent project, not affiliated with or endorsed
  by Anthropic.
- **Third-party services.** GitHub, GitHub Actions, GitHub Pages, crates.io,
  the release CDN and other providers — report those to the provider.
- **Unofficial builds and lookalikes.** Typosquatted packages, renamed
  binaries, lookalike sites, modified install scripts or services claiming to
  be aello are not this project. Official releases are published at
  [github.com/Trengambit/aello3/releases](https://github.com/Trengambit/aello3/releases),
  the source is at
  [github.com/Trengambit/aello3](https://github.com/Trengambit/aello3), and the
  feature site is [aello.8thfloorhq.com](https://aello.8thfloorhq.com).
- Denial of service, spam, social engineering, and anything requiring physical
  access, a compromised machine or someone else's Claude account.
- Automated-scanner output without a demonstrated, practical impact;
  best-practice suggestions with no exploitable effect; reports about a
  different aello version that is no longer supported.
- The content of a repository a user chose to pull and run, or of a prompt a
  user sent to Claude.

## Threat model and design notes

aello is unusual: several things that sound like security boundaries are not.
These are deliberate.

- **Config isolation, not a sandbox.** Each blueprint gets its own
  `.claude-env-<name>/` directory — its own `settings.json`, hooks, skills,
  memory and status line. That keeps configs apart. It does not contain code:
  envs run as you, with the same filesystem and network reach, and share the
  Claude login set with `aello login`. aello is not a container, VM, separate
  user or permission boundary.
- **Permissions are bypassed.** A new env starts with Claude Code's
  permissions bypassed: in its new `settings.json`,
  `permissions.defaultMode: bypassPermissions` and
  `skipDangerousModePermissionPrompt: true`. Inside a session Claude edits,
  commits and pushes without asking. An existing `settings.json` keeps
  whatever you set. Use aello only in repos you trust.
- **A repo becomes instructions.** A repo's `claude-internal/` mirror, its
  `*.NOTE.md` inboxes and its `*.HANDOFF.md` resume notes become instructions
  to an agent running with permissions bypassed. aello does not scan those
  files for malicious instructions. Pull and run only in repos you trust.
- **The guard is a guard against accidents.** The `PreToolUse` guard hook
  denies a list of common risky operations: `git add -A`, force-push,
  `--no-verify`, changing `core.hooksPath`, hand edits of notes, deleting an
  env dir, opening aello's `config.toml` or its config directory (including an
  `AELLO_CONFIG_DIR` override), and so on. It is a guard
  against accidents, not a security boundary, a sandbox or a jail. A
  deliberately crafted command can get around it — that is expected, not a
  vulnerability. Only a specific refusal aello documents is in scope.
- **Hooks are not secret scanners.** The seeded `pre-commit` and `pre-push`
  hooks match common forms of provider keys and tokens, private keys, `.env`
  files, private IPs, email addresses, home paths with a username, and
  credential assignments. They can miss forms they do not know. Without `gh` —
  or when `gh` cannot answer — the pre-push public-repo check lets the push
  through unscanned and says so. A clean hook run is not proof that a repo
  holds no secrets.
- **Symlink checks are per-path.** aello refuses symlinks at the places it
  writes and never reads through a symlinked mirror (a link nested inside the
  mirror's `memory/`, `skills/` or `commands/` is skipped, not followed); it
  refuses a committed env dir, a symlinked resume note for every role, and a
  public-repo mirror stage. Those are checks at specific paths, not a claim
  that every input is trustworthy. A repo's mirror, notes and handoff are
  instructions in any case. A standalone env keeps no mirror, but its handoff
  link is still refused.
- **Checksums are integrity, not signatures.** `install.sh` (when `sha256sum`
  or `shasum` is present) and `aello update` verify the download against the
  release's `SHA256SUMS`. The PowerShell install path has no checksum step.
  `SHA256SUMS` is fetched from the same GitHub release channel as the binary,
  so it catches corruption but is not independent proof against a tampered
  release. The binaries are unsigned; `install.sh` clears macOS's quarantine
  attribute. `aello update` uses GitHub's anonymous API.
- **The login token is a credential.** `oauth_token` is stored in
  `config.toml`. `aello config` prints the file with the token hidden, and the
  guard denies opening `config.toml` or its config directory inside a session, but those are
  accident guards, not encryption or access control. On Unix, aello creates the
  config dir and file owner-only (`0700`/`0600`); on Windows the profile's ACLs
  apply. Do not paste `config.toml` into issues, screenshots or transcripts.
- **Nothing local is encrypted.** Config, env dirs, contextdb transcripts,
  notes, the archive and mirrors are plain files. Protect the machine, your
  home directory and the repos you sync to. Mirrors are committed and pushed;
  do not put secrets in memory, notes, commands or personas.
- **Notes routed to another machine run a command you configure.**
  `[machines.<machine>].note` is split on whitespace with no shell and gets the
  note on stdin; `{env}` and `{from}` are filled in. Only local inbox deliveries
  are logged in `notes.jsonl`; a route that exits 0 has accepted the note, not
  proved the target read it. The security of a configured command and the
  remote machine is the user's responsibility.
- **Dependencies and CI.** aello's own `ci.yml` runs `cargo test` on Linux and
  Windows, and `cargo clippy --all-targets -- -D warnings` and `cargo audit` on
  Linux. (The release workflow's gate runs only `cargo test`.) `Cargo.lock` pins the dependency set.
  Report a vulnerable dependency to its maintainers; a report showing how
  aello's use of it is exploitable is welcome here. The `ci.yml` aello seeds
  into users' projects is a scaffold, not aello's CI.

## Safe harbour

Good-faith security research that respects these rules is welcome and will not
be treated as abuse by the project:

- Test only against your own accounts, projects, config and machines. Do not
  access, modify or delete other people's data, and do not disrupt anything for
  others.
- Do not run high-volume, destructive or automated testing against GitHub, the
  release pipeline, the feature site or other infrastructure; no denial of
  service, spam or social engineering.
- Use temporary test state: a throwaway project, a temporary config dir (for
  example via `AELLO_CONFIG_DIR`) and a stub `claude`. Never use credentials you
  are not authorised to use.
- Do not include live secrets or other people's data in a report or proof of
  concept.
- Give the project a reasonable chance to fix the issue before disclosing it
  publicly, and coordinate a disclosure date with the maintainer.

There is no bug-bounty program and no payment is offered for reports.

## Related

- [README: Read this before you run](README.md#read-this-before-you-run)
- [CONTRIBUTING.md](CONTRIBUTING.md)
- [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
