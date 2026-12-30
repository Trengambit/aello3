"""PreToolUse hook (matcher Bash|PowerShell|Write|Edit|Read|Grep): deny what the rules already forbid.

The /sync rules say never `git add -A`, never `commit -a`, never `--no-verify`,
never force-push; the banner says never hand-edit a `*.NOTE.md` or the env dir.
Text rules get broken (a `git commit -am` swept mirror files into a commit on
2026-10-03); a denial with a reason holds.

aello's config.toml holds the shared token: a `Get-Content` of it put the token
in a transcript on 2026-10-23. `aello config` reads and sets it with the token hidden.
"""
import json
import os
import posixpath
import re
import sys

try:
    data = json.loads(sys.stdin.buffer.read().decode("utf-8-sig", "replace") or "{}")
except Exception:
    sys.exit(0)

tool = data.get("tool_name", "")
inp = data.get("tool_input") or {}

# `git` (or `git.exe`), then any global option before the subcommand: `-C <dir>` or
# `-c <key=value>`, quoted anywhere, a long one (`--no-pager`, `--work-tree=.` or
# `--work-tree <dir>`), `-p` or `-P`.
GIT = r"\bgit(?:\.exe)?(?:\s+(?:-[Cc]\s*(?:[^\s\"';|&]|\"[^\"]*\"|'[^']*')+|--(?:work-tree|git-dir)\s+(?:[^\s\"';|&]+|\"[^\"]*\"|'[^']*')|--[\w-]+(?:=[^\s;|&]+)?|-[pP]\b))*\s+"

# Setting core.hooksPath (any case) by `-c` or `git config`, or unsetting it. Reading it
# and pointing it at `.githooks`, as aello's own note says to, pass.
HOOKS_PATH = (GIT + r"-c\s*[\"']?(?i:core\.hookspath)\s*=(?![\"']?\.githooks/?[\"']?(?:\s|$|[;|&)]))|"
              + GIT + r"config\b[^\n;|&]*\s(?:--unset(?:-all)?|unset)\s[^\n;|&]*(?i:\bcore\.hookspath\b)|"
              + GIT + r"config\b[^\n;|&]*(?i:\bcore\.hookspath)\s+(?![\"']?\.githooks/?[\"']?(?:\s|$|[;|&)]))(?!\d*[<>])[^\s;|&)<>-]")

# Where a PowerShell command starts: the line, after a separator or brace, inside a quoted
# `pwsh -c '...'`, or after `pwsh`, `powershell` or `cmd /c` named from another shell. Its
# short verbs (`del`, `ri`) are ordinary words anywhere else.
PS_START = r"(?:^|[;|&({\n\"']|\b(?:pwsh|powershell)(?:\.exe)?(?:\s+-\w+)*\s|\bcmd(?:\.exe)?\s+/{1,2}[cCkK]\s)\s*"

BASH_RULES = [
    (GIT + r"add\b[^\n;|&]*(\s-[a-zA-Z]*[Au][a-zA-Z]*(?![\w.-])|\s--all\b|\s--update\b|\s\.(\s|$|[;|&)])|\s[\"']?(?:\./|:/)[\"']?(?=\s|$|[;|&)]))", "stage by explicit path, never `git add -A`, `-u`, `.`, `./` or `:/`"),
    (GIT + r"commit\b[^\n;|&]*(\s-a\b|\s-am\b|\s-qam\b|\s-[a-zA-Z]*a[a-zA-Z]*m?\b.*|\s--all\b)", "commit staged paths only, never `git commit -a`"),
    # `-n` alone or after commit's boolean shorts; a `$(...)` on the line is skipped whole.
    (r"\s--no-verify\b|" + GIT + r"commit\b(?:[^\n;|&()]|\([^()\n]*\))*\s-[apioqvsez]*n[a-zA-Z]*\b|" + HOOKS_PATH, "never `--no-verify`, `-n`, or setting or unsetting `core.hooksPath` (`.githooks` aside): a blocked commit means the pre-commit hook found key material"),
    (GIT + r"push\b[^\n;|&]*(\s-[a-zA-Z]*f[a-zA-Z]*\b|\s--force\b|\s--force-with-lease\b|\s\+[^\s;|&])", "never force-push"),
    # Not a dry run: `-n` only lists.
    (GIT + r"clean\b(?![^\n;|&]*\s(?:-[a-zA-Z]*n[a-zA-Z]*|--dry-run)(?![\w-]))[^\n;|&]*\s-[a-zA-Z]*[xX]", "never `git clean -x` or `-X`: the env dir, unread notes and the resume note are gitignored, and it deletes them"),
    (GIT + r"rebase\s+--continue\b|" + GIT + r"checkout\s+--(ours|theirs)\b", "never resolve a rebase inside a session: `git rebase --abort` and report the files"),
    (r"(>>?\s*[^\s;|&<>]*|(?:\b(?:rm|mv|tee|sed\s+-i)|" + PS_START + r"(?i:Remove-Item|ri|del|erase|Move-Item|Set-Content|Add-Content|Out-File))\s[^\n;|&]*)\.NOTE\.md\b", "never edit or delete a `*.NOTE.md` by hand; `aello note` writes them and `aello note --take` moves them"),
    (r"\brm(?!(?:\s+-[\w-]+)*\s+--cached(?:\s|$))(?:\s+-[\w-]+)*?\s+(?:-[a-zA-Z]*[rR][a-zA-Z]*|--recursive)(?=\s)[^\n;|&]*\.claude-env-|" + PS_START + r"(?i:(?:Remove-Item|ri|del|erase|rd|rmdir)(?=[^\n;|&]*\s-r\w*)\s[^\n;|&]*\.claude-env-)", "never delete an env dir; `aello remove` or the user does that"),
]

CONFIG_REASON = ("never open aello's config.toml, it holds the shared token; `aello config` shows it "
                 "with the token hidden and `aello config <key> <value>` sets a key")


def _slash(p):
    return p.replace("\\", "/")


def _norm_path(p):
    """A path compared the way the filesystem takes it: slashes, `~`, `.` and `..`."""
    p = _slash(p)
    if p == "~" or p.startswith("~/"):
        p = _slash(os.path.expanduser("~")).rstrip("/") + p[1:]
    return posixpath.normpath(p) if p else p


def _config_locations():
    """Where aello's config lives on this machine: `AELLO_CONFIG_DIR` or the
    platform default, as config.rs resolves it. Directories and their config.toml."""
    cand = []
    env = os.environ.get("AELLO_CONFIG_DIR", "").strip()
    if env:
        cand += [_norm_path(env), _norm_path(os.path.abspath(env))]
    home = _slash(os.path.expanduser("~")).rstrip("/")
    cand += [
        home + "/.config/aello",  # Linux default (or XDG_CONFIG_HOME/aello below)
        home + "/Library/Application Support/aello",  # macOS default
        home + "/AppData/Roaming/aello/config",  # Windows default
    ]
    appdata = os.environ.get("APPDATA", "").strip()
    if appdata:
        cand.append(_norm_path(appdata) + "/aello/config")
    xdg = os.environ.get("XDG_CONFIG_HOME", "").strip()
    if xdg:
        cand.append(_norm_path(xdg) + "/aello")
    dirs = []
    for d in cand:
        d = d.rstrip("/") or "/"
        if d not in dirs:
            dirs.append(d)
    files = []
    for d in dirs:
        for f in (d + "/config.toml", d + "/config/config.toml"):
            if f not in files:
                files.append(f)
    return dirs, files


# The platform layouts by shape, independent of this machine's home: the guard also
# sees paths spelled for another OS (tests, a symlinked home), and these are the
# only `aello` places that are config. A checkout named `aello` is not one.
DEFAULT_CONFIG_DIR = re.compile(
    r"(?:^|/)(?:\.config/aello|Library/Application Support/aello|AppData/Roaming/aello(?:/config)?)(?:/config(?:\.toml)?)?$", re.I
)
DEFAULT_CONFIG_PARENT = re.compile(r"(?:^|/)(?:\.config|Library/Application Support|AppData/Roaming|AppData)/?$", re.I)

# A shell command that names a config location, e.g. `$env:APPDATA\aello\config\config.toml`
# or `~/.config/aello`.
BASH_CONFIG_DIR = re.compile(
    r"(?:(?:^|[\\/])\.config[\\/]+aello|Library[\\/]+Application Support[\\/]+aello|AppData[\\/]+Roaming[\\/]+aello|"
    r"(?:\$env:APPDATA|%APPDATA%|\$APPDATA|\$\{APPDATA\})[\\/]+aello)(?![\w.-])",
    re.I,
)


def _same(a, b):
    return a.lower() == b.lower() if os.name == "nt" else a == b


def _is_config_path(raw, tool):
    """True for the config.toml, its config dir, or (for Grep) a directory holding it."""
    p = _norm_path((raw or "").rstrip("/\\"))
    if not p or p == ".":
        return False
    dirs, files = _config_locations()
    if any(_same(p, t) for t in dirs + files):
        return True
    if DEFAULT_CONFIG_DIR.search(p):
        return True
    if tool == "Grep":
        for t in dirs + files:
            if _same(t, p) or (t.lower().startswith(p.lower().rstrip("/") + "/") if os.name == "nt" else t.startswith(p.rstrip("/") + "/")):
                return True
        if DEFAULT_CONFIG_PARENT.search(p):
            return True
    return False


def _command_touches_config(cmd):
    norm = _slash(cmd)
    dirs, files = _config_locations()
    home = _slash(os.path.expanduser("~")).rstrip("/")
    for loc in dirs + files:
        variants = {loc}
        if loc.startswith(home + "/"):
            rest = loc[len(home):]
            variants |= {"~" + rest, "$HOME" + rest, "${HOME}" + rest}
        for v in variants:
            if v and ((v.lower() in norm.lower()) if os.name == "nt" else (v in norm)):
                return True
    return bool(BASH_CONFIG_DIR.search(norm))


# The body of a quoted heredoc fed to `aello note` is the note's text: it is
# neither run nor expanded, so naming a guarded file there is not opening it.
NOTE_BODY = re.compile(r"(\baello\s+note\b[^\n;|&()`]*?<<-?\s*(['\"])(\w+)\2[^\n]*\n).*?(^\t*\3$)", re.S | re.M)

# A quoted `-m` message (also clustered, as `-sm`) is text: naming a rule there is
# not breaking it. A double-quoted one holding an unescaped `$` or backtick is
# expanded, so it stays checked.
MESSAGE = re.compile(r"(\s(?:-[a-zA-Z]*m|--message)[= ]?\s*)(\"(?:[^\"\\$`]|\\.)*\"|'[^']*')")

reason = None
cmd = inp.get("command") or ""
if tool == "Bash":
    cmd = NOTE_BODY.sub(lambda m: m.group(1) + m.group(4), cmd)
if tool in ("Read", "Grep", "Write", "Edit") and _is_config_path(inp.get("file_path") or inp.get("path") or "", tool):
    reason = CONFIG_REASON
elif tool in ("Bash", "PowerShell") and _command_touches_config(cmd):
    reason = CONFIG_REASON
elif tool in ("Bash", "PowerShell"):
    cmd = MESSAGE.sub(r"\1''", cmd)
    for pattern, why in BASH_RULES:
        if re.search(pattern, cmd):
            reason = why
            break
elif tool in ("Write", "Edit"):
    path = (inp.get("file_path") or "").replace("\\", "/")
    base = os.path.basename(path)
    if base.endswith(".NOTE.md"):
        reason = "never edit a `*.NOTE.md` by hand; send notes with `aello note`, take them with `aello note --take`"
    elif "/.claude-env-" in posixpath.normpath(path):
        # `..`, `.` and `//` resolved first: skills/mine/../../settings.json is settings.json.
        inside = posixpath.normpath(path).split("/.claude-env-", 1)[1].split("/", 1)
        sub = inside[1] if len(inside) > 1 else ""
        # A folder of its own, and none of aello's four in any case (one folder on Windows and macOS).
        own_skill = re.match(r"skills/(?!(?:sync|handoff|note|note-read)/)[^/]+/.", sub, re.I)
        if base not in (".aello-keep", ".aello-nomirror") and not own_skill and not sub.startswith(("projects/", "inbox/", "commands/")):
            reason = "the env dir is rewritten on every `aello run`; memory under projects/, slash commands under commands/ and skills of your own under skills/ are the parts to edit"

if reason:
    print(json.dumps({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": f"aello: {reason}.",
        }
    }))
