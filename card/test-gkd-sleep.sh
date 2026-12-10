#!/bin/sh
set -eu

HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/System/gkd_sleep.sh"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

fail() {
	echo "gkd sleep: $*" >&2
	exit 1
}

# A suspend that fails its first $1 calls, then succeeds; each call is counted.
suspend_failing() {
	printf '#!/bin/sh\necho x >> "%s/calls"\n[ "$(wc -l < "%s/calls")" -gt %s ]\n' \
		"$TMP" "$TMP" "$1" > "$TMP/suspend"
	chmod 755 "$TMP/suspend"
	rm -f "$TMP/calls"
}

backlight() {
	mkdir -p "$TMP/bl/panel"
	echo "$1" > "$TMP/bl/panel/brightness"
}

run() {
	AGS_SUSPEND="$TMP/suspend" AGS_BACKLIGHT="$TMP/bl" AGS_SLEEP_GAP=0 sh "$SCRIPT"
}

calls() { wc -l < "$TMP/calls" | tr -d ' '; }

backlight 0
suspend_failing 0
run || fail "a sleep the kernel took reported failure"
[ "$(calls)" = 1 ] || fail "a sleep the kernel took was asked $(calls) times"

suspend_failing 1
run || fail "a sleep refused once was not asked again"
[ "$(calls)" = 2 ] || fail "a sleep refused once was asked $(calls) times"

suspend_failing 5
if run; then fail "a sleep refused every time reported success"; fi
[ "$(calls)" = 3 ] || fail "a sleep refused every time was asked $(calls) times, not 3"

# The player woke the handheld between tries: slot lit the backlight, so no second try.
backlight 140
suspend_failing 5
run || fail "giving up because the player woke it reported failure"
[ "$(calls)" = 1 ] || fail "slept again after the player woke it ($(calls) calls)"

echo "gkd sleep: all passed"
