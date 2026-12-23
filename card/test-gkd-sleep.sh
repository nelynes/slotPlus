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
	AGS_SUSPEND="$TMP/suspend" AGS_BACKLIGHT="$TMP/bl" AGS_SLEEP_GAP=0 AGS_RUN="$TMP/run" \
		AGS_AMIXER="$TMP/amixer" AGS_DEBUGFS="$TMP/debug" AGS_SLEEP_WIFI_WAITS=4 \
		SLOT_ROOT="$TMP/card" sh "$SCRIPT"
}

mkdir -p "$TMP/run" "$TMP/card/Logs" "$TMP/debug"
echo ' gpio-134 (                    |avrman-hp-det       ) in  lo IRQ' > "$TMP/debug/gpio"
echo ' gpio-135 (                    |spk-con             ) out hi' >> "$TMP/debug/gpio"
# A DAC whose level nobody has set: the driver says 0.
echo 0 > "$TMP/dac"
cat > "$TMP/amixer" <<EOF
#!/bin/sh
case "\$*" in
*cget*) echo "  : values=\$(cat "$TMP/dac"),\$(cat "$TMP/dac")" ;;
*"sset Digital 100%"*) echo 255 > "$TMP/dac" ;;
esac
EOF
chmod 755 "$TMP/amixer"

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

# basedos-suspend writes back the level it finds: it must find a full one, not the driver's 0.
backlight 0
echo 0 > "$TMP/dac"
printf '#!/bin/sh\ncp "%s/dac" "%s/dac.asleep"\n' "$TMP" "$TMP" > "$TMP/suspend"
rm -f "$TMP/card/Logs/gkd-sleep.log"
run || fail "a sleep reported failure"
[ "$(cat "$TMP/dac.asleep")" = 255 ] || fail "slept with the DAC at $(cat "$TMP/dac.asleep")"
grep -q 'sleep: DAC level 0,0, now 255,255; Wi-Fi down after 0 waits; avrman-hp-det in lo; spk-con out hi;' \
	"$TMP/card/Logs/gkd-sleep.log" || fail "the log: $(cat "$TMP/card/Logs/gkd-sleep.log")"
grep -q 'woke: DAC level 255,255' "$TMP/card/Logs/gkd-sleep.log" || fail "waking was not logged"

# Slot is still letting go of Wi-Fi: wait for it, but not for good.
suspend_failing 0
: > "$TMP/run/slotwifi.on"
(sleep 0.4; rm -f "$TMP/run/slotwifi.on") &
run || fail "a sleep waiting on Wi-Fi reported failure"
wait
tail -n 2 "$TMP/card/Logs/gkd-sleep.log" | grep -q 'Wi-Fi down after [1-9]' || fail "did not wait for Wi-Fi"
: > "$TMP/run/slotwifi.on"
run || fail "a sleep with Wi-Fi left up reported failure"
[ "$(calls)" = 2 ] || fail "Wi-Fi left up kept it from sleeping"
rm -f "$TMP/run/slotwifi.on"

echo "gkd sleep: all passed"
