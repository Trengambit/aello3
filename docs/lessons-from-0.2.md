# Lessons from aello 0.2

Written 2026-10-03 after diffing 0.3's source against 0.2's record of what it
measured. Everything here was learned from a real failure, not reasoned. Most
of 0.2's safeguards are already in 0.3 (listed at the end, so they need not be
re-measured). This page is the rest: what 0.3 lacks, what Claude Code was
measured to do, and the testing traps that made the obvious check agree with
the bug.

## Gaps in 0.3, found by diffing

All five were closed on 2026-10-03; each item says how.

1. **`session_end.py` has no `\\?\` prefix on Windows.** The archive path
   repeats the whole project path inside `<encoded-cwd>`, so a deep project
   pushes it past the 260-char `MAX_PATH` and `open()` fails. Measured at 325
   chars in 0.2: the archive silently degraded to a pointer and the `except`
   recorded it honestly, which is exactly how it stayed invisible. Prefix both
   source and destination with `\\?\` on Windows before opening.
   **Closed:** `long_path()` in `session_end.py` prefixes the archive dir, the
   transcript and the subagent dir. Not yet measured on a real Windows path.
2. **CI runs `cargo test` on `ubuntu-latest` only**, while Windows is a release
   target. 0.2 had the mirror image: for months the suite only ran where a
   human ran it (Windows), so nothing had ever executed it on Linux even though
   CI built a Linux binary every push. Add a `windows-latest` test job and make
   the bump depend on it. Path-separator and CRLF bugs are the ones it finds.
   **Closed:** `test-windows` in `version.yml`; `bump` needs both test jobs.
3. **Seeded skills have `disable-model-invocation: true` and nothing else.** That
   flag blocks only the Skill-tool route. On 2026-08-03 an agent opened
   `SKILL.md` with `Read`, worked through the steps, and reported `/sync` as run
   — unasked, and worse than not running it, because the user then believed a
   checkpoint existed. 0.2 added a banner under the H1 saying the skill is the
   user's to type and that reading the file and doing the steps *is* running
   it, and a test asserting both halves on every seeded skill. The SessionStart
   block in 0.3 says the skills are the user's, which helps, but it is not in
   the file the agent is reading at the moment it decides.
   **Closed:** `skills::banner` puts the line under the H1 of `/sync` and
   `/handoff`; `only_sync_and_handoff_are_user_only` asserts both halves on
   every seeded skill. (`/note` became Claude's to send too, on 2026-10-03.)
4. **The contextdb default is `~/aello/contextdb`**, which is the retired 0.2
   checkout. 363 MB, 12 projects, untracked. Deleting the old checkout wipes
   every archived session.
   **Closed:** the default is the platform data dir and `aello run` moves the
   old dir file by file (`Config::migrate_contextdb`).
5. **Check whether `session_end.py` skips subagent sessions.** 0.2 did; I found
   no sidechain/parent check in 0.3's copy. If it archives them, a `Task`-heavy
   session writes one archive per subagent and the statusline/ledger readers
   count them as sessions.
   **Checked:** it does skip them, with the same `data.get("subagent")` test as
   0.2 (`session_end.py`, right after the payload is read); 0 of 83 archives
   are subagent transcripts. Their transcripts are archived inside the parent
   session's archive, in `<ts>_<sid8>_subagents/`.

## What Claude Code was measured to do

- **Plan limits exist in exactly one place:** the `statusLine` payload
  (`rate_limits.five_hour` / `seven_day`, percentages of the real subscription
  limit, with `resets_at`). No transcript carries them. Present only for a
  subscription session and only after the first API response, so a missing
  limit must drop its segment, never render `0%`. The schema is documented
  inside the `claude` binary and in no `--help`; it was confirmed by
  registering a probe statusline and reading a live payload. The statusline
  runs on every conversation update — 14 times in 76 s, gaps down to 0.35 s —
  so anything it computes must be cached or cheap. It hot-reloads: adding the
  key to a running session's `settings.json` took effect on the next render.
- **The payload's `context_window` carries the model's real window** (1M here,
  not 200k) and `cost.total_cost_usd` is Claude Code's own exact figure. Use
  them; don't recompute.
- **`--thinking-display summarized` is real and undocumented** (found by
  grepping the binary). Without it, every thinking block in a transcript is
  empty with an opaque signature — 2,842 of 2,842 measured. `display` controls
  visibility only; billing is identical.
- **A `PreToolUse` deny works and the matcher scopes it** (measured against
  `Read`: it returned the reason instead of the file; a `Glob` in the same run
  never reached the hook). An unmatched `PreToolUse` group fires on every tool
  call, which on Windows is a Python spawn per `Read` in every env — assert the
  matcher in a test. **Whether `EnterPlanMode`/`ExitPlanMode` emit a
  `PreToolUse` event at all is still UNVERIFIED**: `claude -p` under
  `--permission-mode plan` never called `ExitPlanMode` in three attempts. 0.2
  appended every denial to `<env>/hooks/plan-blocked.log` so the first real
  one would settle it; nothing had been logged by retirement. An empty log
  everywhere means the text is carrying the rule alone.
- **An env-var `CLAUDE_CODE_OAUTH_TOKEN` hides the subscription tier.** The
  account record is built from the variable alone and the fallback that reads
  local account state returns false *because* the variable is set, so every env
  reads as "Claude API" and loses the Opus 1M row. Inference is impossible: the
  `setup-token` credential's only scope is `user:inference`,
  `/api/oauth/profile` returns 403, and `/v1/messages` headers prove a
  subscription but name no plan. Hence `plan` is asked, not derived (0.3 has
  this). The two variables must be **removed before set**, or a parent env's
  value stands in for this machine's answer (watched happen). The Fable row is
  not tier-gated as of 2.1.282.
- **`SessionEnd` fires on `/clear` and on exit; `PostCompact` fires only on
  compaction.** Audited: 265 SessionEnd records, zero PostCompact for any env,
  because a 1M-context session ended with `/clear` never compacts. Claude Code
  deletes its own transcripts after `cleanupPeriodDays` (default 30) and does
  **not** hold the transcript open at SessionEnd on Windows (settled by a real
  `/exit`: sha256 verified, original deleted, archive intact).
- **A SessionStart hook's output is recorded twice in the transcript** (once as
  `hook_success`, once as `hook_additional_context`). Anything counting
  injections must not sum both. Its payload is dominated by the handoff note,
  not the banner: ~300 tokens with no note, ~2,200 with one.
- **If 0.3 ever reads transcripts for usage:** Claude Code writes one record per
  **content block** and repeats the message's whole `usage` on each. Summing
  records overstated output by 68% (218,607 vs 129,877). Dedup by
  `message.id`; tool calls dedup by the `toolu_…` id, not `message.id`;
  `queue-operation` records carry **no `uuid`**. And a record with
  `"role":"user"` is almost never a prompt: 4,539 of 4,895 were tool results.
- **Hook stdin decodes with the console code page on Windows, and does not
  raise.** `sys.stdin.errors` is `surrogateescape`, so a CJK character in a
  path comes back as mojibake plus a lone surrogate and a blanket `except`
  never fires; the cost shows up later as a `transcript_path` that doesn't
  open. 0.3 already uses `utf-8-sig` everywhere — keep it that way in any new
  hook.

## Windows and testing traps

- **Test the copy that actually runs.** Hooks are copied into env dirs; the
  repo's copy sits beside its siblings and behaves differently from one placed
  into a bare dir. Every hard bug in 0.2 came from measuring the convenient
  copy. A guarded `try/ImportError` fallback meant a three-of-five-file vendor
  still "worked" while one feature was silently off across the whole machine
  for two hours, measured healthy twice — the tests ran the repo copy.
- **An empty result is the least trustworthy answer.** Zero matches, nothing
  found and "no records" are indistinguishable from success. 0.2's live-session
  repair matched **0 of 49** stored entries for three versions because it
  compared two spellings of the same endpoint by substring.
- **A guard you added is not a guard you measured.** Watch it catch the case it
  was written for before believing it. Every pre-commit hook 0.2 wired was
  tested by staging a real armored key and watching `git commit` refuse it.
- **Git Bash rewrites a leading-slash argument** to `C:/Program Files/Git/…`.
  `-p "/sync"` was measured "working" because the rewritten path contained a
  space and the model guessed the skill from it. Set `MSYS_NO_PATHCONV=1` when
  testing any `/command` argument from a POSIX shell on Windows.
- **Claude Code runs `statusLine` and hook commands through Git Bash on
  Windows**, so register bare commands on PATH (`aello statusline`), never an
  absolute path with backslashes. A bare command also survives `aello update`
  swapping the binary.
- **`Command::new("claude")` cannot see a `claude.cmd` shim** — `CreateProcess`
  appends only `.exe`. 0.3's `claude_exe()` handles this; remember it when
  writing a fake `claude` for a test (compile a real `.exe`).
- **PowerShell's `$env:X = ''` deletes the variable**, so a test of the
  present-but-empty case written that way measures the absent case and passes.
  Present-but-empty must count as missing; it silenced the check written to
  catch it twice.
- **Every Windows way of creating a text file writes a UTF-8 BOM**, invisibly.
  A parser that reads user-written files must strip it or it refuses the first
  line while blaming a correctly spelled word.
- **A hook run by `sh` with CRLF endings silently fails to execute**, and a file
  with no extension is missed by a `*.sh` gitattributes rule. 0.3 writes
  `.githooks/* text eol=lf`; keep it for any new extensionless script.
- **`include_str!` on a source file that contains its own test** pulls the test
  in, so a literal needle matches its own assertion and the check passes on a
  clean file. Build the needle at runtime.
- **Comparing process-global state (`AELLO_CONFIG_DIR`, cwd) in a unit test
  races across parallel tests.** 0.2 moved such checks to source-level
  assertions or passed the lookup as a parameter.
- **`CLAUDE_CODE_OAUTH_TOKEN` is stripped from every child** (0.3 does this too).
  Any feature that supplies a token through the environment must use a
  different name or it is deleted before use and every env silently falls back
  to interactive login (measured).

## Design rules, each with the incident behind it

- **Fleet-wide behaviour goes in what `place` rewrites, never in the persona.**
  The persona is written once and never clobbered, so an edit there reaches
  *no* existing env, and it is the file most likely to be rewritten wholesale.
  Hooks and generated skills reach every env on its next `aello run`. (A
  dependency-hygiene request asked for the persona, the one place it could not
  work.)
- **Run migrations on every load, not behind a marker.** `migrate_roles` and
  `migrate_personas` ran on every `config::load` so a restored backup healed
  itself instead of loading as `standalone`. A marker is a cache that goes
  stale exactly when the truth moves. Same rule for `core.hooksPath` (per
  clone, so checked every placement; since 0.3.36 set only when no hooks path
  is set, `.git/hooks` holds only samples and `.githooks` only aello's hooks)
  and for anything keyed to an absolute path.
- **`Config` is serialized from its struct**, so any key written into
  `config.toml` by anything else vanishes on the next save. Every writer of a
  config fact must be aello, and there must be exactly one writer of the OAuth
  token: the TUI's `L` login was a second one and wrote plaintext straight back
  after the token had been moved out.
- **Skills are pruned, memory and commands are unions, and that asymmetry is
  the two-machine story.** A skill is regenerated from the role, so a
  mirror-only skill is stale output. A mirror-only memory note is the *other
  machine's committed work*, arriving by `git pull`. The prune deleted it on
  the next launch and the next commit recorded the deletion — reproduced
  against the released binary. 0.3 has `merge`; this is why it must stay.
  Custom commands sit on the memory side for a sharper reason: aello generates
  no fallback copy of them anywhere.
- **`copy_dir_all` must not prune when its source is missing.** The memory
  source encodes `current_dir()`'s exact spelling, so a case-variant launch dir
  points at a directory that never existed, and a wrong derivation is
  indistinguishable from a deletion.
- **A fresh clone must seed the env *from* the mirror.** Without it the first
  `aello run` after a clone seeded a bare env and the prune deleted everything
  the mirror held (11 memory notes, 6 skills). 0.3 does this (`place.rs:392`).
- **`handoff.md` is lowercase because `*.HANDOFF.md` is gitignored** in a repo
  that follows the convention; the snapshot would be silently uncommittable
  under the other name. `/handoff` runs before `/sync` because the snapshot is
  the only copy that crosses machines.
- **Mirror staging is a publish.** aello's own repo was public with 21 tracked
  mirror files — an env's memory, where a credential just used gets written
  down. The fixes were a private mirror destination, a `/sync` step that reads
  the mirror before staging and refuses, and a pre-commit hook. The hook's
  scope is deliberately credentials and passwords only, **not** IPs, hostnames
  or paths: a check that reports identifiers produces a long report that is
  skimmed once and then bypassed with `--no-verify`, taking the real check
  with it. `/sync` with no destination treats "cannot tell the visibility" as
  unanswered, not private.
- **A hand-written `requirements.txt` listing only direct imports is the same
  finding as no lock at all**, which an existence check misses. The seeded CI
  detects the ecosystem at run time, not at seed time, because aello cannot
  know a project's stack when it places into it, and a guess seeds a workflow
  that fails forever in the other kind of repo. A `/sync` lock step must
  report and never generate: compiling a lock changes what installs, and on a
  live system that is a deploy. A committed lock is not a deployed dependency.
- **Fail fast on a missing credential**, because the measured response to a
  late failure is the user pasting the key into chat — one OpenRouter key
  reached 12 transcript records that way. Config-file reads and keys inlined
  into `curl` are how secrets actually leak; `printenv`/`echo $VAR` appeared
  zero times in 83 findings, so a command-text pattern guard was rejected.
- **Notes:** the inbox is read only at the target's next SessionStart, often
  hours later, while other envs keep writing — so notes stack and are never
  replaced (a `cat >` lost an unread note on 2026-09-30). `/note-read` takes
  the inbox before reading it, so a note arriving meanwhile starts a fresh
  file. The hook announces and never consumes, or `/note-read` always finds
  nothing. Casing is exact on a case-sensitive filesystem, silently.
- **Never delete and recreate a GitHub release:** the draft state 404s
  `aello update`. Never add `--locked` when a job commits a version bump
  without touching `Cargo.lock`. Checkout needs `fetch-depth: 0` +
  `fetch-tags: true` or every version looks unreleased.
- **Dormant is not broken, and silence is the characteristic bug.** Ask what a
  feature would look like if it were already broken; here the answer has
  almost always been "exactly like this".

## Already carried into 0.3 (verified by grep, 2026-10-03)

`utf-8-sig` on all four hooks; credential scrub incl. the two plan variables,
removed before set; `plan` asked only when stdin is a terminal; `claude.{ext}`
lookup; `~\` in `expand_home`; `.exe.old-<pid>` rename-aside on Windows
update; `cleanupPeriodDays` 10 with the 365 migration; SessionStart announces
the inbox and consumes only the handoff; `.aello-keep`, `.aello-nomirror`,
lowercase `handoff.md`, `merge` for memory, no prune on missing source, seed
from mirror on fresh clone; `encode_project_path` from the handed path;
`aello-pre-commit v<N>` marker, `.githooks/* text eol=lf`, `hooksPath` re-run;
`gh repo view --json visibility` before staging the mirror; `Env:` trailer;
`--thinking-display summarized`; `hasCompletedOnboarding`; bare
`aello statusline`; `SHA256SUMS` verify; no `--locked`; `fetch-depth: 0`.
