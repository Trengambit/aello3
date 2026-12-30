"""SessionEnd hook: archive the session to contextdb.

Writes to $AELLO_CONTEXTDB/<project>/<env>/:
  <ts>_<sid8>_transcript.jsonl  a sha256-verified copy of the transcript
  <ts>_<sid8>_subagents/        sha256-verified copies of the subagent transcripts, if any
  <ts>_<sid8>_end.jsonl         one record: handoff note, reason, archive status

Claude Code's own transcript is never deleted, so `--resume` keeps working;
`cleanupPeriodDays` in settings.json bounds how long it stays.
"""
import hashlib
import json
import os
import sys
from datetime import datetime, timezone

try:
    data = json.loads(sys.stdin.buffer.read().decode("utf-8-sig", "replace") or "{}")
except Exception:
    sys.exit(0)


def long_path(p):
    """Windows: without the long-path prefix, open() fails past 260 chars, and an
    archive path repeats the project path (0.2 measured 325 chars)."""
    if os.name != "nt" or not p or p.startswith("\\\\?\\"):
        return p
    return "\\\\?\\" + os.path.abspath(p)


env_dir = os.environ.get("CLAUDE_CONFIG_DIR", "")
if data.get("subagent") or not env_dir:
    sys.exit(0)

agent = os.path.basename(os.path.normpath(env_dir)).removeprefix(".claude-env-")
project = os.path.basename(os.path.dirname(os.path.normpath(env_dir))) or "unknown"
base = os.environ.get("AELLO_CONTEXTDB") or os.path.join(env_dir, "contextdb")
out_dir = long_path(os.path.join(base, project, agent))
try:
    os.makedirs(out_dir, exist_ok=True)
except Exception:
    sys.exit(0)

ts = datetime.now(timezone.utc).strftime("%Y%m%d_%H%M%S")
session = data.get("session_id", "unknown")
prefix = os.path.join(out_dir, f"{ts}_{session[:8]}")

handoff = ""
try:
    root = os.path.dirname(os.path.normpath(env_dir))  # the env dir sits at the project root
    note = os.path.join(root, f"{agent}.HANDOFF.md")
    if not os.path.islink(note):  # a linked resume note is not ours to read
        with open(note, encoding="utf-8", errors="replace") as f:
            handoff = f.read().strip()
except Exception:
    pass


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def copy_verified(src_path, dest):
    with open(src_path, "rb") as src, open(dest, "wb") as out:
        for chunk in iter(lambda: src.read(1 << 20), b""):
            out.write(chunk)
    return sha256(src_path) == sha256(dest)


transcript = data.get("transcript_path", "")
archived = verified = ""
if transcript:
    dest = f"{prefix}_transcript.jsonl"
    try:
        verified = "sha256" if copy_verified(long_path(transcript), dest) else "MISMATCH"
        archived = os.path.basename(dest)
    except Exception as e:
        verified = f"error: {type(e).__name__}"

# Claude Code keeps subagent transcripts in <transcript minus .jsonl>/subagents/.
sub_archived = 0
sub_verified = ""
sub_dir = long_path(os.path.join(os.path.splitext(transcript)[0], "subagents")) if transcript else ""
if sub_dir and os.path.isdir(sub_dir):
    dest_dir = f"{prefix}_subagents"
    try:
        os.makedirs(dest_dir, exist_ok=True)
        ok = True
        for name in sorted(os.listdir(sub_dir)):
            path = os.path.join(sub_dir, name)
            if os.path.isfile(path):
                ok = copy_verified(path, os.path.join(dest_dir, name)) and ok
                sub_archived += 1
        sub_verified = "sha256" if ok else "MISMATCH"
    except Exception as e:
        sub_verified = f"error: {type(e).__name__}"

record = {
    "timestamp": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "agent": agent,
    "session": session,
    "trigger": data.get("reason", "unknown"),
    "kind": "session_end",
    "handoff": handoff,
    "transcript": transcript,
    "transcript_archived": archived,
    "transcript_verified": verified,
    "subagents_archived": sub_archived,
    "subagents_verified": sub_verified,
}
try:
    with open(f"{prefix}_end.jsonl", "w", encoding="utf-8") as f:
        f.write(json.dumps(record, ensure_ascii=False) + "\n")
except Exception:
    pass
