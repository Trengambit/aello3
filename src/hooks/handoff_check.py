"""PostToolUse hook (matcher Write|Edit): check a just-written `*.HANDOFF.md`
against the /handoff skill — 400 words, the required sections — and tell the
model what to fix before it replies. Silent for every other file."""
import json
import os
import re
import sys

try:
    data = json.loads(sys.stdin.buffer.read().decode("utf-8-sig", "replace") or "{}")
except Exception:
    sys.exit(0)

path = ((data.get("tool_input") or {}).get("file_path") or "")
if not path.endswith(".HANDOFF.md"):
    sys.exit(0)
if os.path.islink(path):
    sys.exit(0)  # a linked resume note is not ours to read or judge
try:
    with open(path, encoding="utf-8", errors="replace") as f:
        text = f.read()
except OSError:
    sys.exit(0)

LIMIT = 400
problems = []
words = len(text.split())
if words > LIMIT:
    problems.append(f"{words} words, limit {LIMIT}")
for section in ("## Goal", "## Done this session", "## Next"):
    if not re.search(rf"^{re.escape(section)}\s*$", text, re.M):
        problems.append(f"no `{section}` section")
if re.search(r"\b(?!ed25519\b)(?=[0-9a-f]*[a-f])(?=[0-9a-f]*[0-9])[0-9a-f]{7,40}\b", text):
    problems.append("looks like a commit sha; use subjects, /sync rebases")

if problems:
    print(json.dumps({
        "hookSpecificOutput": {
            "hookEventName": "PostToolUse",
            "additionalContext": f"Handoff check on {os.path.basename(path)}: " + "; ".join(problems) + ". Fix it before replying.",
        }
    }))
