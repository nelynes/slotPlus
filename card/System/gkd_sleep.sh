#!/bin/sh
# The GKD 350H Ultra's sleep, run by slot (DSOS_SLEEP) when it dozes: BasedOS's basedos-suspend,
# which sleeps and returns once the handheld is awake, with the DAC's volume put back.
#
# The kernel can refuse for a moment (the Wi-Fi driver busy mid-transfer; plorpOS saw it on the
# same handheld and asks again). A refused sleep would leave the handheld dark but awake in a
# pocket, so ask up to three times, two seconds apart. Slot runs this in the background, so
# between tries the player may already have woken it: slot darkens the backlight to 0 when it
# dozes and lights it again on waking, so a lit backlight means stop.
set -u

SUSPEND="${AGS_SUSPEND:-/usr/sbin/basedos-suspend}"
BACKLIGHT="${AGS_BACKLIGHT:-/sys/class/backlight}"
TRIES="${AGS_SLEEP_TRIES:-3}"
GAP="${AGS_SLEEP_GAP:-2}"

dark() {
	for b in "$BACKLIGHT"/*/brightness; do
		[ -r "$b" ] || continue
		[ "$(cat "$b" 2>/dev/null)" = 0 ] || return 1
	done
	return 0
}

n=0
while [ "$n" -lt "$TRIES" ]; do
	if [ "$n" -gt 0 ]; then
		sleep "$GAP"
		dark || exit 0
	fi
	"$SUSPEND" && exit 0
	n=$((n + 1))
done
exit 1
