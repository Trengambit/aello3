"""PreToolUse hook (matcher EnterPlanMode|ExitPlanMode): plan mode is denied in
every aello env. The per-prompt rules ask for no plans; this enforces it."""
import json
import sys

try:
    payload = json.loads(sys.stdin.buffer.read().decode("utf-8-sig", "replace") or "{}")
except Exception:
    sys.exit(0)

if payload.get("tool_name") not in ("EnterPlanMode", "ExitPlanMode"):
    sys.exit(0)

print(json.dumps({
    "hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": "deny",
        "permissionDecisionReason": (
            "Plan mode is disabled in every aello environment. Do not present a "
            "plan for approval. Ask a short question, or do the work."
        ),
    }
}))
