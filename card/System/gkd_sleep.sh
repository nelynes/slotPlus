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
AMIXER="${AGS_AMIXER:-amixer}"
WIFI_MARK="${AGS_RUN:-/run}/slotwifi.on"
WIFI_WAITS="${AGS_SLEEP_WIFI_WAITS:-12}"
GPIO="${AGS_DEBUGFS:-/sys/kernel/debug}/gpio"
LOG="${SLOT_ROOT:-/mnt/sdcard}/Logs/gkd-sleep.log"
LOG_KEEP=200

dark() {
	for b in "$BACKLIGHT"/*/brightness; do
		[ -r "$b" ] || continue
		[ "$(cat "$b" 2>/dev/null)" = 0 ] || return 1
	done
	return 0
}

level() {
	$AMIXER -c 0 cget 'name=Digital Playback Volume' 2>/dev/null | sed -n 's/.*: values=//p'
}

# The two amplifiers' pins and the jack's, as "spk-con out hi".
pins() {
	sed -n 's/.*|\([^ ]*\(spk-con\|hp-con\|hp-det\)\) *) *\([a-z]*\) *\([a-z]*\).*/\1 \3 \4;/p' \
		"$GPIO" 2>/dev/null | tr '\n' ' '
}

wifi() { if [ -e "$WIFI_MARK" ]; then echo up; else echo down; fi; }

note() {
	[ -d "${LOG%/*}" ] || return 0
	echo "$(date '+%F %T') $*" >> "$LOG" 2>/dev/null
}

if [ -f "$LOG" ] && [ "$(wc -l < "$LOG")" -gt "$LOG_KEEP" ]; then
	tail -n $((LOG_KEEP / 2)) "$LOG" > "$LOG.tmp" 2>/dev/null && mv -f "$LOG.tmp" "$LOG"
fi

# Slot lets go of Wi-Fi as it dozes: asleep halfway through that, the supplicant can be left stuck.
w=0
while [ -e "$WIFI_MARK" ] && [ "$w" -lt "$WIFI_WAITS" ]; do
	dark || exit 0
	sleep 0.25 2>/dev/null || sleep 1
	w=$((w + 1))
done

# The DAC's level, which basedos-suspend reads now and writes back after waking. Slot sets its
# volume in its own sound and never this, and the driver's idea of a level nobody has set needn't
# be what the chip plays at (full, from power-on). Written back, that could be silence.
was=$(level)
$AMIXER -c 0 -q sset Digital 100% 2>/dev/null
note "sleep: DAC level $was, now $(level); Wi-Fi $(wifi) after $w waits; $(pins)"

n=0
while [ "$n" -lt "$TRIES" ]; do
	if [ "$n" -gt 0 ]; then
		sleep "$GAP"
		dark || exit 0
	fi
	if "$SUSPEND"; then
		note "woke: DAC level $(level); $(pins)"
		exit 0
	fi
	note "the kernel refused to sleep"
	n=$((n + 1))
done
exit 1
