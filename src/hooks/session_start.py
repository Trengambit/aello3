"""SessionStart hook: tell the session it runs under aello, deliver the /handoff
resume note (consuming the file), and announce unread /note inbox entries
(never consuming them — /note-read is the one reader).

The note is consumed only on a fresh start (`source` startup or clear). A
resumed or compacted session already has its history, so there it is only
announced and left for the next fresh start."""
import json
import os
import sys

try:
    data = json.loads(sys.stdin.buffer.read().decode("utf-8-sig", "replace") or "{}")
except Exception:
    sys.exit(0)

env_dir = os.environ.get("CLAUDE_CONFIG_DIR", "")
if not env_dir:
    sys.exit(0)
agent = os.path.basename(os.path.normpath(env_dir)).removeprefix(".claude-env-")
root = os.path.dirname(os.path.normpath(env_dir))  # the env dir sits at the project root

parts = [f"""## You are running under aello

This is the aello environment `{agent}`; its config dir is `{env_dir}`.
- That dir is gitignored and rewritten on every `aello run`: don't hand-edit its skills, settings or hooks. An empty `.aello-keep` beside a `SKILL.md` keeps that skill.
- `/sync` and `/handoff` are the user's to type, never yours to run or to carry out by reading their SKILL.md. If one seems due, say so.
- `/note` is both yours and the user's: when another env needs to act on or know something, send it yourself with the note skill instead of making it a step for the user, and tell the user which env got it.
- When the user asks you to read your notes (in any wording), use the note-read skill. Never edit or delete a `*.NOTE.md` by hand.
- Other envs may share this repo and working tree. Your commits are attributed to `{agent}`."""]

inbox = os.path.join(root, f"{agent}.NOTE.md")
try:
    mtime = os.stat(inbox).st_mtime
    with open(inbox, encoding="utf-8") as f:
        senders = [l[8:].split(" — ")[0].strip() for l in f if l.startswith("## from ")]
    senders = [s for s in senders if s]
    # What was just announced counts as seen, so the first prompt does not announce
    # the same notes again; a later append still has a newer mtime.
    try:
        with open(os.path.join(env_dir, ".notes-seen"), "w") as f:
            f.write(str(mtime))
    except OSError:
        pass
    # An empty or heading-less file is not a note (a partial write, say).
    if senders:
        n = len(senders)
        who = ", ".join(dict.fromkeys(senders))
        parts.append(f"## Unread notes\n\n{n} note{'s' if n != 1 else ''} waiting in `{agent}.NOTE.md` from {who}. In your first reply, run the note-read skill and handle them alongside the user's message; don't wait to be asked.")
except Exception:
    pass

try:
    open_files = sorted(f for f in os.listdir(os.path.join(env_dir, "inbox")) if f.endswith(".md"))
    if open_files:
        parts.append(f"## Open notes\n\n{len(open_files)} file{'s' if len(open_files) != 1 else ''} in `{env_dir}/inbox/` hold notes taken by an earlier /note-read and not finished. In your first reply, run the note-read skill and finish them.")
except OSError:
    pass

adopted = os.path.join(env_dir, ".aello-adopted")
try:
    if os.environ.get("AELLO_HEADLESS"):
        raise OSError  # `aello run -p`: it waits for the next interactive start, like the resume note
    with open(adopted, encoding="utf-8") as f:
        body = f.read().strip()
    os.remove(adopted)
    if body:
        parts.append(f"## The mirror at launch\n\n{body}\n\nTell the user in one line what it says.")
except Exception:
    pass

handoff = os.path.join(root, f"{agent}.HANDOFF.md")
taken = f"{handoff}.taken-{os.getpid()}"
try:
    if os.path.islink(handoff):
        pass  # a linked resume note is not ours to read or consume
    elif os.environ.get("AELLO_HEADLESS"):
        pass  # `aello run -p`: the note waits for the next interactive start
    elif data.get("source") in ("resume", "compact"):
        if os.path.exists(handoff):
            parts.append(f"## Handoff waiting\n\n`{agent}.HANDOFF.md` holds a resume note; it loads at the next fresh start. Mention it to the user in one line.")
    else:
        os.replace(handoff, taken)  # take it first, so a racing write lands in a new file
        with open(taken, encoding="utf-8", errors="replace") as f:
            body = f.read().strip()
        os.remove(taken)
        if body:
            parts.append(f"## Resume note from your last session\n\nThe file has been consumed.\n\n{body}")
except Exception:
    pass

print(json.dumps({
    "hookSpecificOutput": {
        "hookEventName": "SessionStart",
        "additionalContext": "\n\n---\n\n".join(parts),
    }
}))
