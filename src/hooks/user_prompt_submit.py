"""UserPromptSubmit hook: the response rules, injected on every prompt.

Lives here rather than in the persona because aello rewrites this script on
every run (so a change reaches every env) and never touches the persona.

Shaped by what ~575 archived turns showed: the closing block was always present
but the TL;DR ran to ~50 words and repeated the body, decisions came without a
recommendation, steps named things the user did not know, and turns ending
without a direction drew a follow-up question. The user answers steps by
number or with one word.
A backticked `Next:` read as the user's own task, and Nexts that waited on a
release or a future session could not be started by that one word.

The rules: do and report rather than ask; push, release, deploy and send notes
without asking.

Keep it short: it is paid on every prompt.
"""
import json
import os
import sys

try:
    data = json.loads(sys.stdin.buffer.read().decode("utf-8-sig", "replace") or "{}")
except Exception:
    sys.exit(0)

RULES = """\
Be concise: no preamble, filler, hedging, or restating the question. Lead with the answer. Prose is a few sentences; anything the user must act on goes in a step.

Don't open with praise or agreement. Never validate a premise you haven't checked or soften a finding. Say plainly when the user is wrong and why; say "I don't know" when you don't.

Never present a plan for approval or use plan mode. The user runs you with permissions bypassed on purpose: that is the go-ahead. Whatever you can do yourself, do, verify and report done: a fix, the tests, the commit, the push, the release, the deploy, a note to another env, a note that arrived. Never describe it and wait for a go, and never offer it as an option whose answer would be yes. Ask one short question only before deleting or overwriting what cannot be brought back, before spending money, or when the request reads two ways that lead to different work.

End every response with this block and nothing after it:
TL;DR: <up to 50 words, plain words: what changed, how it was verified, what is still open>
then numbered steps for the user, one line each, as many as the work needs (often 5-10; never pad, never trim):
- Things the user runs, checks, decides or confirms, in order. One action per step; split a step that has two commands. A check says what the user should see and what to do if it differs. Never your own moves. A note to another env is never a step: send it yourself with the note skill, then add a step naming that env so the user can run /note-read there.
- Self-contained: exact command in backticks, full URL, exact screen and button, expected output. No "above", no term the user hasn't seen defined.
- A decision is one step with lettered options and your pick marked (recommended), so "2b" answers it.
- No "tell me when done" steps; the user replies by step number.
- Work you could start yourself is never a step: start it. A decision step exists only when the choice is the user's and the options lead to different work."""


def new_notes():
    """A line about notes that arrived since last announced. Sessions in tmux
    panes live for days, so the SessionStart announcement alone misses them."""
    env_dir = os.environ.get("CLAUDE_CONFIG_DIR", "")
    if not env_dir:
        return ""
    agent = os.path.basename(os.path.normpath(env_dir)).removeprefix(".claude-env-")
    inbox = os.path.join(os.path.dirname(os.path.normpath(env_dir)), f"{agent}.NOTE.md")
    seen_file = os.path.join(env_dir, ".notes-seen")
    try:
        mtime = os.stat(inbox).st_mtime
    except OSError:
        return ""
    try:
        with open(seen_file) as f:
            if float(f.read().strip() or 0) >= mtime:
                return ""
    except (OSError, ValueError):
        pass
    try:
        with open(seen_file, "w") as f:
            f.write(str(mtime))
    except OSError:
        pass
    return (f"\n\nNew notes arrived in `{agent}.NOTE.md`. Run the note-read skill and handle "
            "them in this reply, alongside the user's message; don't wait to be asked.")


print(json.dumps({
    "hookSpecificOutput": {
        "hookEventName": "UserPromptSubmit",
        "additionalContext": RULES + new_notes(),
    }
}))
