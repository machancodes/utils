#!/bin/bash
# Manage jitter as a launchd background service.
#
# Usage: ./service.sh <command> [period]
#
# Commands:
#   start [period]   Install and start the service (restarts it if already running).
#                    Recompiles jitter if jitter.swift is newer than the binary.
#   stop             Stop the service and remove its plist.
#   status           Show whether the service is running and its pid.
#   help             Show this help.
#
# Parameters:
#   period           Seconds between mouse jiggles, whole number >= 1.
#                    Default: $JITTER_PERIOD, or 60.
#
# Environment overrides (defaults in brackets):
#   JITTER_PERIOD    Default period when none is passed       [60]
#   JITTER_LABEL     launchd service label                    [com.user.jitter]
#   JITTER_LOG       File for the service's stdout/stderr     [/tmp/jitter.log]
#
# Examples:
#   ./service.sh start                  # every 60s
#   ./service.sh start 30               # every 30s
#   JITTER_LOG=~/jitter.log ./service.sh start

set -euo pipefail

DEFAULT_PERIOD=${JITTER_PERIOD:-60}
LABEL=${JITTER_LABEL:-com.user.jitter}
LOG=${JITTER_LOG:-/tmp/jitter.log}

SCRIPT="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)/$(basename "${BASH_SOURCE[0]:-$0}")"
DIR="$(dirname "$SCRIPT")"
BIN=$DIR/jitter
PLIST=$HOME/Library/LaunchAgents/$LABEL.plist
DOMAIN=gui/$(id -u)

usage() {
    sed -n '2,/^$/s/^# \{0,1\}//p' "$SCRIPT"
}

stop() {
    launchctl bootout "$DOMAIN/$LABEL" 2>/dev/null || true
}

start() {
    local period=${1:-$DEFAULT_PERIOD}
    [[ $period =~ ^[1-9][0-9]*$ ]] || { echo "period must be a whole number of seconds >= 1, got: '$period'" >&2; exit 1; }

    if [[ ! -x $BIN || $DIR/jitter.swift -nt $BIN ]]; then
        echo "Compiling jitter..."
        swiftc -O "$DIR/jitter.swift" -o "$BIN"
        echo "Binary changed: re-add $BIN in System Settings > Privacy & Security > Accessibility."
    fi

    mkdir -p "$(dirname "$PLIST")"
    cat > "$PLIST" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>$LABEL</string>
    <key>ProgramArguments</key>
    <array>
        <string>$BIN</string>
        <string>$period</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>$LOG</string>
    <key>StandardErrorPath</key>
    <string>$LOG</string>
</dict>
</plist>
EOF

    stop
    launchctl bootstrap "$DOMAIN" "$PLIST"
    echo "Started: jittering every ${period}s. Log: $LOG"
}

case ${1:-} in
    start)  start "${2:-}" ;;
    stop)   stop; rm -f "$PLIST"; echo "Stopped and removed." ;;
    status) launchctl print "$DOMAIN/$LABEL" 2>/dev/null | grep -E '^\s*(state|pid) =' || echo "Not running." ;;
    help|-h|--help) usage ;;
    *)      usage >&2; exit 1 ;;
esac
