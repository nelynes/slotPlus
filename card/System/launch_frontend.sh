#!/bin/sh
SD="${SLOT_ROOT:-/mnt/sdcard}"
SYS="$SD/System"
RUN="${AGS_RUN:-/run}"
LOGS="$SD/Logs"
SESSION_MAX=65536
NEW="$SD/System.new"
# slotPlus 3.4: the version an update replaced, kept until the next one. A new version that
# never reaches the shelf in TRIES starts is put back by it.
PREV="$SD/System.previous"
UNPROVEN="$SD/Cache/update.unproven"
ROLLED_BACK="$SD/Cache/update.rolledback"
TRIES="${AGS_TRIES:-3}"
# The GKD 350H Ultra on BasedOS (BasedOS exports every key of its release file, named BASEDOS_*
# from 0.0.1-pre.10 on and BASEOS_* before): no LED, no lid, no boot-resource partition, and its
# own splash and sleep programs.
GKD=
[ "${BASEOS_TARGET:-${BASEDOS_TARGET:-}}" = gkd350hultra ] && GKD=1
if [ -n "$GKD" ]; then
	SPLASH="${AGS_SPLASH:-/usr/bin/basedos-splash}"
	# slot's sleep hook (named for the RG DS+, which used it first): BasedOS's deep sleep, which
	# also puts the DAC's volume back on waking.
	# gkd_sleep.sh asks again if the kernel refuses for a moment.
	export DSOS_SLEEP="${DSOS_SLEEP:-$SYS/gkd_sleep.sh}"
	# BasedOS reports BASEOS_PANEL_ROTATION_CCW=270, which slot reads as a clockwise turn (as on
	# the RG28XX), but the GKD's picture came out upside down (first boot, 2026-12-10): its panel
	# wants the other quarter turn.
	export SLOT_ROTATE="${SLOT_ROTATE:-ccw}"
	# From 0.0.2, BasedOS turns every program's picture itself, a copy of each frame. slot turns
	# its own as it draws, so it asks for the panel as it is. Older BasedOS doesn't look at this.
	export BASEDOS_DRM_ROTATE_DISABLE="${BASEDOS_DRM_ROTATE_DISABLE:-1}"
	# BasedOS leaves debugfs unmounted; slot reads the headphone jack's pin from it.
	DEBUGFS="${AGS_DEBUGFS:-/sys/kernel/debug}"
	[ -e "$DEBUGFS/gpio" ] || ${AGS_MOUNT:-mount} -t debugfs debugfs "$DEBUGFS" 2>/dev/null
else
	SPLASH="${AGS_SPLASH:-/usr/bin/baseos-splash}"
fi
MV="${AGS_MV:-mv}"
HOLD="${AGS_HOLD:-2}"
SYNC="${AGS_SYNC:-sync}"
LOADER="${AGS_LOADER:-/lib/ld-linux-aarch64.so.1}"
export SLOT_ROOT="$SD"
export SLOT_RUN="$RUN"

mkdir -p "$LOGS" 2>/dev/null
for f in slot.log slot.log.1 slot-session.log slot-session.log.1 slot-card.log ags-shutdown-trace.log input-trace.log; do
	[ -f "$SD/$f" ] && mv -f "$SD/$f" "$LOGS/$f"
done
[ -d "$SD/crash" ] && [ ! -e "$LOGS/crash" ] && mv "$SD/crash" "$LOGS/crash"

[ $(wc -c < "$LOGS/slot-session.log" 2>/dev/null || echo 0) -gt "$SESSION_MAX" ] \
	&& mv -f "$LOGS/slot-session.log" "$LOGS/slot-session.log.1"

log() {
	echo "$(date '+%F %T') $*" >> "$LOGS/slot-session.log" 2>/dev/null
}

now() {
	cut -d' ' -f1 /proc/uptime 2>/dev/null || date +%s
}

shown=
say() {
	if [ -n "$shown" ]; then
		left="$(awk -v a="$shown" -v b="$(now)" -v h="$HOLD" \
			'BEGIN { l = h - (b - a); if (l > 0) printf "%.2f", l; else print 0 }')"
		[ "$left" = 0 ] || sleep "$left"
	fi
	if [ -n "$GKD" ]; then
		"$SPLASH" "$1" 2>/dev/null
	else
		"$SPLASH" --important -1 "$1" 2>/dev/null
	fi
	shown="$(now)"
}

# Moves one file of the update into System, the one it replaces into System.previous.
# slot and this script are copied there instead, so System never goes without them.
put() {
	[ -e "$NEW/$1" ] || return 0
	if [ -e "$SYS/$1" ] && [ ! -e "$PREV/$1" ]; then
		mkdir -p "$(dirname "$PREV/$1")" || return 1
		case "$1" in
		slot | launch_frontend.sh) cp -p "$SYS/$1" "$PREV/$1" || return 1 ;;
		*) $MV -f "$SYS/$1" "$PREV/$1" || return 1 ;;
		esac
	fi
	mkdir -p "$(dirname "$SYS/$1")" && $MV -f "$NEW/$1" "$SYS/$1"
}

apply_update() {
	[ -d "$NEW" ] || return 0
	if [ ! -f "$NEW/.manifest" ]; then
		log "discarded an unfinished update"
		rm -rf "$NEW"
		return 0
	fi
	# A fresh update clears the last one kept; one the power cut short goes on with it.
	if [ ! -e "$NEW/.applying" ]; then
		rm -rf "$PREV"
		: > "$NEW/.applying"
	fi
	log "applying update"
	say "UPDATING SLOT"
	while IFS= read -r f; do
		case "$f" in
		"" | slot | launch_frontend.sh) continue ;;
		esac
		put "$f" || { log "update: could not move $f"; say "UPDATE FAILED"; return 1; }
	done < "$NEW/.manifest"
	for f in slot launch_frontend.sh; do
		put "$f" || { log "update: could not move $f"; say "UPDATE FAILED"; return 1; }
	done
	$SYNC
	(cd "$SYS" && find . -type f) | sed 's|^\./||' | while IFS= read -r f; do
		grep -qxF "$f" "$NEW/.manifest" && continue
		mkdir -p "$(dirname "$PREV/$f")" && $MV -f "$SYS/$f" "$PREV/$f" || rm -f "$SYS/$f"
	done
	find "$SYS" -mindepth 1 -type d -empty -delete 2>/dev/null
	mkdir -p "$SD/Cache" && echo 0 > "$UNPROVEN"
	rm -rf "$NEW"
	$SYNC
	log "update applied"
	say "UPDATE COMPLETE"
	exec /bin/sh "$SYS/launch_frontend.sh"
}

apply_update

# slotPlus 3.4: slot clears $UNPROVEN once it has drawn its first frame. A new version that
# has started TRIES times without getting there is swapped for the one before it.
roll_back() {
	[ -f "$UNPROVEN" ] || return 0
	tries="$(cat "$UNPROVEN" 2>/dev/null)"
	case "$tries" in '' | *[!0-9]*) tries=0 ;; esac
	if [ "$tries" -lt "$TRIES" ] || [ ! -f "$PREV/slot" ] || [ ! -f "$PREV/launch_frontend.sh" ]; then
		echo $((tries + 1)) > "$UNPROVEN"
		return 0
	fi
	log "update: the new version never started; going back to the one before"
	say "RESTORING LAST VERSION"
	rm -rf "$SD/System.failed"
	$MV "$SYS" "$SD/System.failed" && $MV "$PREV" "$SYS" || {
		[ -d "$SYS" ] || $MV "$SD/System.failed" "$SYS"
		log "update: could not go back"
		rm -f "$UNPROVEN"
		return 0
	}
	rm -rf "$SD/System.failed"
	rm -f "$UNPROVEN"
	: > "$ROLLED_BACK"
	$SYNC
	exec /bin/sh "$SYS/launch_frontend.sh"
}

roll_back

pid="$(cat "$RUN/slot-led.pid" 2>/dev/null)"
if [ -z "$GKD" ] && { [ -z "$pid" ] || [ ! -d "/proc/$pid" ]; }; then
	sh "$SYS/led.sh" once
	sh "$SYS/led.sh" loop > /dev/null 2>&1 &
	echo $! > "$RUN/slot-led.pid"
fi

pid="$(cat "$RUN/slot-lid.pid" 2>/dev/null)"
if [ -z "$GKD" ] && { [ -z "$pid" ] || [ ! -d "/proc/$pid" ]; }; then
	sh "$SYS/lid.sh" loop > /dev/null 2>&1 &
	echo $! > "$RUN/slot-lid.pid"
fi

echo "|/bin/sh $SYS/coresave.sh %p %s %e %t" > /proc/sys/kernel/core_pattern 2>/dev/null

[ -f "$RUN/slotlink.session" ] && sh "$SYS/slotlink.sh" link down > /dev/null 2>&1
[ -f "$RUN/slotwifi.on" ] && sh "$SYS/slotlink.sh" wifi stop > /dev/null 2>&1

logo="$SD/Config/bootlogo.bmp"
[ -f "$logo" ] || logo="$SYS/bootlogo.bmp"
# The H700's boot-resource partition; the GKD's logo lives elsewhere (not done yet).
if [ -z "$GKD" ] && [ -f "$logo" ] && ! cmp -s "$logo" "$SD/Cache/bootlogo.installed"; then
	log "installing boot logo"
	say "INSTALLING BOOT LOGO"
	"$LOADER" "$SYS/slot" --install-bootlogo >> "$LOGS/slot-session.log" 2>&1
fi

[ -f "$LOGS/slot.log" ] && mv -f "$LOGS/slot.log" "$LOGS/slot.log.1"

# An empty Config/trace on the card turns on slot's timing log: every five
# seconds of play, the core's frame rate and frame times, and the sound
# buffer's level, into Logs/slot.log.
[ -f "$SD/Config/trace" ] && export SLOT_TRACE=1 && log "trace on"
# On the GKD, Config/trace also records every input device slot opens and every button and stick
# event, into Logs/input-trace.log, while the port is new.
[ -n "$GKD" ] && [ -f "$SD/Config/trace" ] && export SLOT_TRACE_INPUT=1
# With it, armGBA writes its Wireless Adapter's commands and messages to Logs/rfu-trace.log
# (the last session's kept as rfu-trace.log.1).
if [ -n "${SLOT_TRACE:-}" ]; then
	[ -f "$LOGS/rfu-trace.log" ] && mv -f "$LOGS/rfu-trace.log" "$LOGS/rfu-trace.log.1"
	export ARMGBA_RFU_TRACE="$LOGS/rfu-trace.log"
fi
log "exec $SYS/slot"

exec "$LOADER" "$SYS/slot" > "$LOGS/slot.log" 2>&1
