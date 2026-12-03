#!/bin/sh
# The plugin's session-boundary hook: past a context line, the session hands
# off.
#
# The manifest registers this script twice, each time with the verb it
# listens for. `close` runs after a Bash call (PostToolUse): when the command
# ran `meshwork close <id>` and the session's context is past the line, it
# adds one sentence to the agent's context. `start` runs before a Bash call
# (PreToolUse): when the command runs `meshwork start <id>` past the line, it
# refuses the call with the same sentence, once per session and task. The
# same start run again goes through, so an agent with a reason to go on can.
# Whenever it speaks it appends the landing checklist: what stopping here
# would leave behind.
#
# Claude Code gives a hook no context size, so the size is read from the
# transcript the hook input names: the last main-thread assistant record's
# usage, input + cache_creation + cache_read. The transcript is written
# behind the conversation: before a call the hook reads the turn before it,
# and a session's first call finds no record at all.
#
# The verb is read from the input's "command" string alone, at a place where
# the shell would run it; the input also carries the command's output, which
# can quote either verb. What was refused is remembered in the gitignored
# cache of the session's own store and nowhere else; a session whose project
# has no store, working another repo's, gets the sentence at `start` too and
# no refusal. Exit 0 always, and silence wherever the hook cannot know: a
# subagent, no transcript, no usage record.
set -u

verb=${1:-}
project=${CLAUDE_PROJECT_DIR:-$PWD}
store=$project/docs/meshwork

input=$(cat)

# One character of a JSON string, an escape taken whole, so a match can never
# run past the quote that closes the string it began in.
ch='([^"\\]|\\.)'

# The string a key of the input holds, its escapes as written.
field() {
  printf '%s\n' "$input" \
    | sed -En 's/.*"'"$1"'"[[:space:]]*:[[:space:]]*"('"$ch"'*)".*/\1/p' \
    | head -n 1
}

# The boundary is the main session's: a subagent has a context of its own.
if printf '%s\n' "$input" | grep -Eq '"agent_id"[[:space:]]*:'; then
  exit 0
fi

# A command the shell would run: at the start of the string or after a
# separator (a newline arrives as the two characters \n), past any leading
# VAR=value words, the program `meshwork` by any path, then the verb and an
# id. A verb named inside a message, a pattern or another verb's argument
# sits at none of those places.
sep='([;|&(]|\\n)'
assign='([A-Za-z_][A-Za-z0-9_]*=([^ "\\]|\\.)* +)*'
runs="\"command\"[[:space:]]*:[[:space:]]*\"($ch*$sep)? *$assign([^ \"\\\\;|&()]*/)?meshwork +$verb +[A-Za-z0-9][A-Za-z0-9_-]*"
ran=$(printf '%s\n' "$input" | grep -Eo "$runs" | head -n 1)
[ -n "$ran" ] || exit 0
id=${ran##* }

# The session's own last usage record. A subagent's result is recorded on the
# main thread too, as a `user` line with a usage object of the same shape, so
# the record must be an assistant's. No transcript or no record leaves this
# empty, which counts as a context of 0.
usage=$(grep -F '"usage":{"input_tokens":' "$(field transcript_path)" 2>/dev/null \
  | grep -vF '"isSidechain":true' \
  | grep -F '"type":"assistant"' \
  | tail -n 1 \
  | grep -o '"usage":{"input_tokens":.*' \
  | cut -b1-600)

# The first number a key holds in the usage record. The record's nested
# iterations list repeats every key further on, so the first is the total.
tokens() {
  rest=${usage#*\""$1"\":}
  if [ "$rest" = "$usage" ]; then
    echo 0
    return
  fi
  rest=${rest%%[!0-9]*}
  echo "${rest:-0}"
}
context=$(($(tokens input_tokens) + $(tokens cache_creation_input_tokens) + $(tokens cache_read_input_tokens)))

# The line is the store's own when its config names one: the key
# `handoff_above_tokens` on a line of its own under a `[session]` header, a
# whole number of tokens of at least 1, with underscores between its digits
# and a comment after it allowed. The table runs from its header to the next
# header. A store that names no line, or anything that is not such a number,
# gets 750,000, and so does a project with no store. A number too large to
# compare is a line no session reaches.
line=750000
sp='[[:space:]]*'
own=$(sed -En "/^$sp\[${sp}session$sp\]$sp(#.*)?\$/,/^$sp\[/s/^${sp}handoff_above_tokens$sp=$sp([1-9][0-9_]*)$sp(#.*)?\$/\1/p" \
  "$store/config.toml" 2>/dev/null | head -n 1 | tr -d _)
[ -z "$own" ] || line=$own
[ "$context" -gt "$line" ] 2>/dev/null || exit 0

said="meshwork: context is $((context / 1000))K tokens; this store hands off above $((line / 1000))K — write the handoff on the next task and stop; do not start another."

# The landing checklist: what a session that stopped here would leave behind,
# a line each, and only the lines there is something to say on. Git answers
# for the store's uncommitted paths. The project's own shim answers for the
# tasks this session claimed and left in `doing` (the shim's session author
# is `claude (<session id>)`), and for the next ready task and whether a
# handoff waits on it; both are reads. Whatever cannot be asked is left out:
# no store, no git, no shim, a binary that refuses the query. Every value
# printed is a count or an id, so a line needs no JSON escaping, and its
# line break is written as the JSON escape \n. The session id goes into the
# query's text, so it is cut down to the characters an id is made of.
checklist() {
  paths=$(git --no-optional-locks -C "$project" status --porcelain -- docs/meshwork 2>/dev/null | grep -c .)
  case $paths in
    0) ;;
    1) printf '%s' '\n- 1 path under docs/meshwork is uncommitted' ;;
    *) printf '%s' "\\n- $paths paths under docs/meshwork are uncommitted" ;;
  esac

  next=$(cd "$project" && "$store/meshwork" ready --json 2>/dev/null \
    | sed -n 's/.*"rows":\[{[^}]*"id":"\([A-Za-z0-9_-]*\)".*/\1/p' \
    | head -n 1)
  session=$(field session_id | tr -cd 'A-Za-z0-9_-')
  rows=$(cd "$project" && "$store/meshwork" q "
    SELECT 'doing' AS k, id FROM tasks
      WHERE status = 'doing' AND claimed_by = 'claude ($session)'
    UNION ALL
    SELECT CASE WHEN handoff IS NULL THEN 'bare' ELSE 'handed' END AS k, id FROM tasks
      WHERE id = '$next'
    ORDER BY id" 2>/dev/null)
  doing=$(printf '%s\n' "$rows" \
    | sed -n 's/^doing | \([A-Za-z0-9_-]*\)$/\1/p' \
    | paste -sd, - \
    | sed 's/,/, /g')
  if [ -n "$doing" ]; then
    printf '%s' "\\n- this session still holds in doing: $doing"
  fi
  if printf '%s\n' "$rows" | grep -q "^handed | $next\$"; then
    printf '%s' "\\n- next ready is $next, which carries a handoff"
  elif printf '%s\n' "$rows" | grep -q "^bare | $next\$"; then
    printf '%s' "\\n- next ready is $next, which carries no handoff"
  fi
}

speak() {
  printf '{"hookSpecificOutput":{"hookEventName":"%s","additionalContext":"%s%s"}}\n' "$1" "$said" "$(checklist)"
}

case $verb in
  close)
    speak PostToolUse
    ;;
  start)
    refused="$(field session_id) $id"
    seen=$store/.cache/session-boundary
    if grep -Fqx "$refused" "$seen" 2>/dev/null; then
      exit 0
    fi
    # A refusal nothing remembers could never be passed: without a store, or
    # a cache that can be written, the sentence arrives and the start goes
    # ahead.
    if [ -d "$store" ] && { mkdir -p "$store/.cache" && printf '%s\n' "$refused" >>"$seen"; } 2>/dev/null; then
      printf '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"%s To start %s anyway, say why and run the same start again.%s"}}\n' "$said" "$id" "$(checklist)"
    else
      speak PreToolUse
    fi
    ;;
esac
exit 0
