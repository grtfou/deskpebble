#!/usr/bin/env bash
# Stop hook for Claude Code (see CLAUDE.md, section 3). It stops the agent once when
#   - files changed after doc/handoff.md was last updated, or
#   - an English document (name.md) changed after its Traditional Chinese copy (name.zh-TW.md).
# Changes it has reported once are not reported again.

set -u
input=$(cat)

cd "${CLAUDE_PROJECT_DIR:-$(dirname "$0")/../..}" 2>/dev/null || exit 0
git_dir=$(git rev-parse --git-dir 2>/dev/null) || exit 0
stamp="$git_dir/claude-docs-check.stamp"

# The agent is already answering a reminder from this hook: note that, and let it stop.
if printf '%s' "$input" | grep -Eq '"stop_hook_active"[[:space:]]*:[[:space:]]*true'; then
  touch "$stamp"
  exit 0
fi

handoff=doc/handoff.md

# newer A B: A was modified after B, or B does not exist.
newer() { [ ! -e "$2" ] || [ -n "$(find "$1" -prune -newer "$2" 2>/dev/null)" ]; }
# JSON string escaping for a path.
esc() { printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g'; }

stale=""
behind=""
while IFS= read -r line; do
  path=${line:3}
  case "$path" in *' -> '*) path=${path##* -> } ;; esac
  path=${path#\"}
  path=${path%\"}
  [ -f "$path" ] || continue
  newer "$path" "$stamp" || continue   # reported before

  case "$path" in
    doc/handoff.md | doc/handoff.zh-TW.md) ;;
    *) newer "$path" "$handoff" && stale="$stale\\n  $(esc "$path")" ;;
  esac

  case "$path" in
    *.zh-TW.md) ;;
    *.md)
      copy="${path%.md}.zh-TW.md"
      if [ -f "$copy" ] && newer "$path" "$copy"; then
        behind="$behind\\n  $(esc "$path") -> $(esc "$copy")"
      fi
      ;;
  esac
done < <(git -c core.quotepath=false status --porcelain -uall)

[ -z "$stale$behind" ] && exit 0

reason="Before you stop (CLAUDE.md, section 3):"
if [ -n "$stale" ] && [ ! -e "$handoff" ]; then
  reason="$reason\\ndoc/handoff.md does not exist. Write doc/project.md and doc/handoff.md first (CLAUDE.md, section 1). Changed files:$stale"
elif [ -n "$stale" ]; then
  reason="$reason\\nThese files changed after doc/handoff.md was last updated. Update doc/handoff.md (Last updated, Done this round, Blockers / known issues, Next Steps), then doc/handoff.zh-TW.md:$stale"
fi
if [ -n "$behind" ]; then
  reason="$reason\\nThese English documents changed after their Traditional Chinese copies. Bring the copies up to date:$behind"
fi
reason="$reason\\nIf a change is not from your work (for example, the user's own edit) and needs no entry, say so in one line and stop."

printf '{"decision":"block","reason":"%s"}\n' "$reason"
