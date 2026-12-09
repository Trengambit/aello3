"""Notification hook (matcher idle_prompt|permission_prompt): ring the bell in
this pane's tty so tmux flags the window (`!` in the status bar, cleared when
you switch to it). Envs live in tmux panes for days; this shows which one
waits for you. Does nothing outside tmux."""
import os
import subprocess
import sys

pane = os.environ.get("TMUX_PANE")
if not os.environ.get("TMUX") or not pane:
    sys.exit(0)
try:
    tty = subprocess.run(["tmux", "display-message", "-p", "-t", pane, "#{pane_tty}"], capture_output=True, text=True, timeout=3).stdout.strip()
    if tty:
        with open(tty, "w") as f:
            f.write("\a")
except Exception:
    pass
