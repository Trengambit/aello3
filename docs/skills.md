# Skills

Every env is seeded with four skills, three for a standalone blueprint, which
has no `/sync`. `aello run` regenerates them each time.
To keep your own version of one, put an empty `.aello-keep` file beside its
`SKILL.md`. An `.aello-nomirror` file keeps a skill dir out of the tracked mirror.
A skill of your own, in a folder of its own under the env's `skills/`, is
mirrored and reaches your other desks at their next launch, like a memory note.

| skill | who runs it | what it does |
|---|---|---|
| `/handoff` | you | Writes `<name>.HANDOFF.md`, a resume note capped at 400 words. The next fresh interactive session gets it at boot and the file is removed; a resume, compact or headless run keeps it for that fresh start. |
| `/sync` | you | Leaves nothing behind: updates memory and the docs the role owns (against a checklist of every command, key, hook, skill and screen), runs `aello mirror`, checks for sensitive content, commits (`Env: <name>` trailer), pulls with rebase, pushes, and for the maintainer and local roles deploys per `## Deploy` in `CLAUDE.md`, asking once and writing that section when it is missing. The maintainer's first sync creates the GitHub repo private when there is no `origin`; a contributor without one commits and reports local only. The local role commits without pulling or pushing, and skips the commit when there is no `.git`. Only for maintainer, contributor and local roles. |
| `/note <Env>… [brief]` | you, or Claude whenever another env needs to act on or know something | Writes a note and delivers it with `aello note`. Names are matched case-insensitively against your blueprints, and an unknown name is refused with suggestions. Inboxes are appended to, never overwritten. |
| `/note-read` | you, or Claude when you ask it to "read your notes" | Moves the inbox aside, acts on each note, and deletes it once every note is handled. |

The usual end of a session is `/handoff`, then `/sync`, then `/clear`.

`/sync`, `/handoff` and `/note-read` carry `model: opus` and `effort: high`,
so they run on Opus at high effort whatever the blueprint's model; Claude Code
returns to the session's model and effort on your next prompt. `/note` stays
on the session model, because Claude sends notes in the middle of other work.

## Inboxes

Notes for an env collect in `<Env>.NOTE.md` at its project root:
- When a session starts with unread notes, or with notes an earlier `/note-read` left
  open, its first reply runs `/note-read` and handles them alongside your message.
- A session that is already running does the same in its reply to your next prompt
  after a note arrives. You never need to ask.
- No hook or env deletes an inbox: `/note-read` takes it with `aello note
  --take`, `aello archive` moves it with the env, and a user can remove it.
- Every local inbox delivery is logged in `<config dir>/notes.jsonl`; a note
  routed to another machine is not logged there.

`aello note` finds the target's project:
1. Inside a session, an env placed in the session's own project — the env
   dir's parent, even from a subdirectory — gets the note there.
2. Otherwise every placement counts, the current directory's included: the
   projects recorded each time you `aello run`.
3. When none is recorded, it searches your home directory 4 levels deep.

If the env is placed in more than one project, it asks for `--project`. One
project under two spellings (a relative or `..` path, a symlinked home) counts
as one.
