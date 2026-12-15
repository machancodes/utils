#!/usr/bin/env bash
# kill-abandoned.sh — find and terminate abandoned (orphaned) processes on macOS.
#
# A process counts as "abandoned" when ALL of these hold:
#   - it is owned by you (never touches root/system processes)
#   - its parent died, so it was reparented to launchd (PPID 1)
#   - launchd is NOT managing it (not a LaunchAgent / brew service / login item)
#   - it is not an app bundle, framework, or Apple system binary
#   - it is not a known intentional daemon (tmux server, ssh-agent, ...)
#   - it has been running at least --min-age minutes
#
# Headless browsers are also targeted, whoever their parent is: any process of
# yours launched with --headless / -headless, or a headless_shell /
# chrome-headless-shell binary (Puppeteer, Playwright, Selenium, ...). Only the
# top-level browser is listed; its helper processes exit with it. Pass
# --no-headless to skip this step.
#
# Zombies (<defunct>) are only reported: they can't be killed themselves, and
# killing their parent (often a browser or IDE) is rarely what you want.
#
# Usage:
#   ./kill-abandoned.sh                 # dry run: list candidates only
#   ./kill-abandoned.sh --kill          # ask before terminating each one
#   ./kill-abandoned.sh --kill --yes    # terminate all without asking
# Options:
#   --min-age N   only consider processes older than N minutes (default 60)
#   --grace N     seconds to wait after SIGTERM before SIGKILL (default 5)
#   --no-headless don't target headless browsers
#   --notify      post a macOS notification with the result (for scheduled runs)

set -euo pipefail

MODE=list
ASSUME_YES=0
MIN_AGE_MIN=60
GRACE=5
HEADLESS=1
NOTIFY=0

# Daemons that legitimately detach from their parent; never touched.
ALLOWLIST_RE='^(tmux|screen|SCREEN|ssh-agent|gpg-agent|mosh-server|emacs|nvim|Xquartz|dbus-daemon)$'
# Command lines of headless browsers.
HEADLESS_RE='(^|[[:space:]])--?headless([=[:space:]]|$)|headless[-_]shell'
# Paths that belong to apps or the OS.
PROTECTED_PATH_RE='(\.app/|\.framework/|^/System/|^/usr/libexec/|^/usr/sbin/|^/Library/Apple/|^Contents/)'

while [[ $# -gt 0 ]]; do
  case "$1" in
    --kill)    MODE=kill ;;
    --yes|-y)  ASSUME_YES=1 ;;
    --min-age) MIN_AGE_MIN="$2"; shift ;;
    --grace)   GRACE="$2"; shift ;;
    --no-headless) HEADLESS=0 ;;
    --notify)  NOTIFY=1 ;;
    -h|--help) sed -n '2,31p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
  shift
done

me=$(id -un)

notify() {
  [[ $NOTIFY -eq 1 ]] || return 0
  osascript -e 'on run argv' \
    -e 'display notification (item 1 of argv) with title "Abandoned processes"' \
    -e 'end run' "$1" >/dev/null 2>&1 || true
}

# etime is [[dd-]hh:]mm:ss -> seconds
etime_to_sec() {
  local t=$1 d=0 h=0 m=0 s=0
  [[ $t == *-* ]] && { d=${t%%-*}; t=${t#*-}; }
  IFS=: read -r a b c <<<"$t"
  if [[ -n ${c:-} ]]; then h=$a; m=$b; s=$c; else m=$a; s=$b; fi
  echo $(( 10#$d*86400 + 10#$h*3600 + 10#$m*60 + 10#$s ))
}

# PIDs launchd is supervising in your user domain.
managed=" $(launchctl list 2>/dev/null | awk 'NR>1 && $1 ~ /^[0-9]+$/ {printf "%s ", $1}') "

candidates=()
seen=" "
# comm (the executable path, may contain spaces) goes last so it parses whole.
while read -r pid ppid user stat etime exe; do
  [[ $ppid == 1 && $user == "$me" ]] || continue
  [[ $pid == "$$" ]] && continue
  [[ $managed == *" $pid "* ]] && continue
  [[ $stat == *Z* ]] && continue
  [[ $exe =~ $PROTECTED_PATH_RE ]] && continue
  [[ $(basename "$exe") =~ $ALLOWLIST_RE ]] && continue
  (( $(etime_to_sec "$etime") >= MIN_AGE_MIN * 60 )) || continue
  args=$(ps -o args= -p "$pid" 2>/dev/null) || continue
  candidates+=("$pid|$etime|orphan|$args")
  seen+=" $pid "
done < <(ps -axo pid=,ppid=,user=,stat=,etime=,comm=)

if [[ $HEADLESS -eq 1 ]]; then
  # First pass: every headless process of yours; second pass keeps only the
  # top-level ones (whose parent isn't itself headless).
  headless=()
  hpids=" "
  while read -r pid ppid user stat etime args; do
    [[ $user == "$me" && $stat != *Z* ]] || continue
    [[ $args =~ $HEADLESS_RE ]] || continue
    headless+=("$pid|$ppid|$etime|$args")
    hpids+="$pid "
  done < <(ps -axo pid=,ppid=,user=,stat=,etime=,args=)
  for h in ${headless[@]+"${headless[@]}"}; do
    IFS='|' read -r pid ppid etime args <<<"$h"
    [[ $hpids == *" $ppid "* || $seen == *" $pid "* ]] && continue
    (( $(etime_to_sec "$etime") >= MIN_AGE_MIN * 60 )) || continue
    candidates+=("$pid|$etime|headless|$args")
    seen+=" $pid "
  done
fi

zombies=$(ps -axo pid=,ppid=,stat= | awk '$3 ~ /Z/ {print $1, $2}')

if [[ ${#candidates[@]} -eq 0 ]]; then
  echo "No abandoned processes or headless browsers found (min age ${MIN_AGE_MIN}m)."
else
  printf '%-7s %-12s %-9s %s\n' PID AGE KIND COMMAND
  for c in "${candidates[@]}"; do
    IFS='|' read -r pid etime kind args <<<"$c"
    printf '%-7s %-12s %-9s %.100s\n' "$pid" "$etime" "$kind" "$args"
  done
fi

if [[ -n $zombies ]]; then
  echo
  echo "Zombies (not killed; they go away when their parent exits or reaps them):"
  while read -r zpid zppid; do
    printf '  zombie %-7s parent %-7s %s\n' "$zpid" "$zppid" "$(pcomm=$(ps -o comm= -p "$zppid" 2>/dev/null); echo "${pcomm##*/}")"
  done <<<"$zombies"
fi

if [[ ${#candidates[@]} -eq 0 ]]; then
  notify "Done. No abandoned processes found."
  exit 0
fi
if [[ $MODE == list ]]; then
  echo
  echo "Dry run. Re-run with --kill to terminate."
  notify "Found ${#candidates[@]} abandoned process(es). Run with --kill to terminate."
  exit 0
fi

echo
killed=0
names=""
for c in "${candidates[@]}"; do
  IFS='|' read -r pid etime kind args <<<"$c"
  if [[ $ASSUME_YES -eq 0 ]]; then
    read -r -p "Terminate $pid ($(printf '%.60s' "$args"))? [y/N] " ans </dev/tty
    [[ $ans =~ ^[Yy]$ ]] || continue
  fi
  name=$(ps -o comm= -p "$pid" 2>/dev/null) || true
  kill -TERM "$pid" 2>/dev/null || { echo "  $pid already gone"; continue; }
  for ((i = 0; i < GRACE * 10; i++)); do
    kill -0 "$pid" 2>/dev/null || break
    sleep 0.1
  done
  if kill -0 "$pid" 2>/dev/null; then
    kill -KILL "$pid" 2>/dev/null && echo "  $pid killed (SIGKILL)"
  else
    echo "  $pid terminated"
  fi
  killed=$((killed + 1))
  names+="${names:+, }${name##*/}"
done
echo "Done: $killed process(es) terminated."
if [[ $killed -gt 0 ]]; then
  notify "Done. Terminated $killed process(es): $names"
else
  notify "Done. Nothing needed terminating."
fi
