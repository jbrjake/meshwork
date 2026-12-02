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
#
# Claude Code gives a hook no context size, so the size is read from the
# transcript the hook input names: the last main-thread assistant record's
# usage, input + cache_creation + cache_read. The transcript is written
# behind the conversation, so the number can trail it by a turn.
#
# The verb is read from the input's "command" string alone, at a place where
# the shell would run it; the input also carries the command's output, which
# can quote either verb. What was refused is remembered in the gitignored
# cache of the session's own store and nowhere else; a session whose project
# has no store, working another repo's, gets the sentence at `start` too and
# no refusal. Exit 0 always, and silence wherever the hook cannot know: a
# subagent, no transcript, no usage record.
set -u

line=750000
verb=${1:-}
store=${CLAUDE_PROJECT_DIR:-$PWD}/docs/meshwork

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
[ "$context" -gt "$line" ] || exit 0

said="meshwork: context is $((context / 1000))K tokens; this store hands off above $((line / 1000))K — write the handoff on the next task and stop; do not start another."

speak() {
  printf '{"hookSpecificOutput":{"hookEventName":"%s","additionalContext":"%s"}}\n' "$1" "$said"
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
      printf '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"%s To start %s anyway, say why and run the same start again."}}\n' "$said" "$id"
    else
      speak PreToolUse
    fi
    ;;
esac
exit 0
