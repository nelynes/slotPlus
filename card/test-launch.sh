#!/bin/sh
set -eu

HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/System/launch_frontend.sh"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

setup() {
	rm -rf "$TMP/card" "$TMP/run"
	mkdir -p "$TMP/card/System" "$TMP/run"
	: > "$TMP/card/System/led.sh"
	: > "$TMP/card/System/lid.sh"
}

launch() {
	SLOT_ROOT="$TMP/card" AGS_RUN="$TMP/run" AGS_SPLASH="$TMP/splash" AGS_HOLD=0 \
		AGS_MV="${MV_FAKE:-mv}" AGS_SYNC="$TMP/sync" sh "$SCRIPT" 2>/dev/null || true
}

printf '#!/bin/sh\necho "$*" >> "%s"\n' "$TMP/splash.log" > "$TMP/splash"
chmod 755 "$TMP/splash"
printf '#!/bin/sh\necho sync >> "%s"\n' "$TMP/sync.log" > "$TMP/sync"
chmod 755 "$TMP/sync"

stage() {
	rm -f "$TMP/splash.log"
	mkdir -p "$TMP/card/System.new"
	cp "$SCRIPT" "$TMP/card/System/launch_frontend.sh"
	echo old > "$TMP/card/System/slot"
	cp "$SCRIPT" "$TMP/card/System.new/launch_frontend.sh"
	echo new > "$TMP/card/System.new/slot"
	: > "$TMP/card/System.new/led.sh"
	: > "$TMP/card/System.new/lid.sh"
}

manifest() {
	printf '%s\n' launch_frontend.sh slot led.sh lid.sh "$@" > "$TMP/card/System.new/.manifest"
}

fail() {
	echo "launch: $*" >&2
	exit 1
}

printf '#!/bin/sh\necho "$*" >> "%s"\n' "$TMP/slot.log" > "$TMP/loader"
chmod 755 "$TMP/loader"

logo_boot() {
	rm -f "$TMP/splash.log" "$TMP/slot.log"
	: > "$TMP/splash.log"
	: > "$TMP/slot.log"
	SLOT_ROOT="$TMP/card" AGS_RUN="$TMP/run" AGS_SPLASH="$TMP/splash" AGS_HOLD=0 \
		AGS_LOADER="$TMP/loader" AGS_SYNC="$TMP/sync" sh "$SCRIPT" 2>/dev/null || true
}

setup
mkdir -p "$TMP/card/Config" "$TMP/card/Cache"
echo mine > "$TMP/card/Config/bootlogo.bmp"
logo_boot
grep -q 'INSTALLING BOOT LOGO' "$TMP/splash.log" || fail "a new logo showed no pill"
grep -q -- '--install-bootlogo' "$TMP/slot.log" || fail "a new logo was not installed"
[ "$(grep -n -- '--install-bootlogo' "$TMP/slot.log" | cut -d: -f1)" = 1 ] || fail "slot started before the logo installed"

cp "$TMP/card/Config/bootlogo.bmp" "$TMP/card/Cache/bootlogo.installed"
logo_boot
[ ! -s "$TMP/splash.log" ] || fail "an installed logo showed a pill: $(cat "$TMP/splash.log")"
! grep -q -- '--install-bootlogo' "$TMP/slot.log" || fail "an installed logo was installed again"

rm "$TMP/card/Config/bootlogo.bmp"
echo shipped > "$TMP/card/System/bootlogo.bmp"
logo_boot
grep -q 'INSTALLING BOOT LOGO' "$TMP/splash.log" || fail "going back to the slot logo showed no pill"

setup
logo_boot
[ ! -s "$TMP/splash.log" ] || fail "a card with no logo showed a pill"
! grep -q -- '--install-bootlogo' "$TMP/slot.log" || fail "a card with no logo ran the install"

setup
echo "old run" > "$TMP/card/slot.log"
echo "older run" > "$TMP/card/slot.log.1"
echo "12:00:00 exec" > "$TMP/card/slot-session.log"
echo "alarm" > "$TMP/card/slot-card.log"
echo "boot" > "$TMP/card/ags-shutdown-trace.log"
echo "keys" > "$TMP/card/input-trace.log"
mkdir -p "$TMP/card/crash"
echo "pid=1" > "$TMP/card/crash/cores.log"
launch
for f in slot.log slot.log.1 slot-session.log slot-card.log ags-shutdown-trace.log input-trace.log crash; do
	[ ! -e "$TMP/card/$f" ] || fail "$f was left at the root of the card"
done
[ "$(cat "$TMP/card/Logs/slot.log.1")" = "old run" ] || fail "the last run's log was not kept"
[ "$(cat "$TMP/card/Logs/slot-card.log")" = "alarm" ] || fail "slot-card.log did not move"
[ "$(cat "$TMP/card/Logs/ags-shutdown-trace.log")" = "boot" ] || fail "the shutdown trace did not move"
[ "$(cat "$TMP/card/Logs/input-trace.log")" = "keys" ] || fail "the input trace did not move"
[ "$(cat "$TMP/card/Logs/crash/cores.log")" = "pid=1" ] || fail "crash/ did not move"
[ "$(head -1 "$TMP/card/Logs/slot-session.log")" = "12:00:00 exec" ] || fail "the session log lost its history"
tail -1 "$TMP/card/Logs/slot-session.log" | grep -Eq '^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9:]{8} exec ' \
	|| fail "the session line has no date: $(tail -1 "$TMP/card/Logs/slot-session.log")"

setup
mkdir -p "$TMP/card/Logs"
echo "this run" > "$TMP/card/Logs/slot.log"
launch
[ "$(cat "$TMP/card/Logs/slot.log.1")" = "this run" ] || fail "slot.log did not rotate"

setup
mkdir -p "$TMP/card/Logs"
head -c 70000 /dev/zero | tr '\0' 'x' > "$TMP/card/Logs/slot-session.log"
launch
[ "$(wc -c < "$TMP/card/Logs/slot-session.log.1")" -eq 70000 ] || fail "a full session log did not rotate"
[ "$(grep -c . "$TMP/card/Logs/slot-session.log")" = "1" ] || fail "the new session log did not start fresh"

setup
mkdir -p "$TMP/card/Logs"
head -c 1000 /dev/zero | tr '\0' 'x' > "$TMP/card/Logs/slot-session.log"
launch
[ ! -e "$TMP/card/Logs/slot-session.log.1" ] || fail "a small session log rotated"

setup
printf 'echo "$*" >> "%s"\n' "$TMP/link.log" > "$TMP/card/System/slotlink.sh"
launch
[ ! -e "$TMP/link.log" ] || fail "tore down a link no earlier run left up"
: > "$TMP/run/slotlink.session"
launch
[ "$(cat "$TMP/link.log" 2>/dev/null)" = "link down" ] || fail "a link left up by a crashed run was not torn down"

setup
stage
echo stale > "$TMP/card/System/stale.txt"
mkdir -p "$TMP/card/System.new/bezels"
echo png > "$TMP/card/System.new/bezels/640x480.png"
manifest bezels/640x480.png
launch
[ "$(cat "$TMP/card/System/slot")" = new ] || fail "a complete staging folder did not replace slot"
[ -f "$TMP/card/System/bezels/640x480.png" ] || fail "a nested file was not moved into System"
[ ! -e "$TMP/card/System/stale.txt" ] || fail "a file the release does not ship was kept"
[ ! -e "$TMP/card/System.new" ] || fail "System.new was left behind"
grep -q "UPDATING SLOT" "$TMP/splash.log" 2>/dev/null || fail "no UPDATING SLOT toast"
grep -q "UPDATE COMPLETE" "$TMP/splash.log" 2>/dev/null || fail "no UPDATE COMPLETE toast"
[ "$(grep -c sync "$TMP/sync.log" 2>/dev/null)" -ge 2 ] || fail "the swap did not sync before and after clearing System.new"

setup
stage
launch
[ "$(cat "$TMP/card/System/slot")" = old ] || fail "a staging folder without a manifest was applied"
[ ! -e "$TMP/card/System.new" ] || fail "a staging folder without a manifest was kept"
[ ! -s "$TMP/splash.log" ] || fail "a discarded staging folder showed a toast"

setup
stage
echo new > "$TMP/card/System/a.txt"
echo new > "$TMP/card/System.new/b.txt"
echo old > "$TMP/card/System/b.txt"
manifest a.txt b.txt
launch
[ "$(cat "$TMP/card/System/a.txt")" = new ] || fail "a file moved before the power cut was lost"
[ "$(cat "$TMP/card/System/b.txt")" = new ] || fail "a half-applied swap did not finish"
[ "$(cat "$TMP/card/System/slot")" = new ] || fail "a half-applied swap did not replace slot"
[ ! -e "$TMP/card/System.new" ] || fail "System.new was left after finishing a swap"

setup
stage
manifest
{
	echo '#!/bin/sh'
	echo "[ -f \"\$SLOT_ROOT/System/launch_frontend.sh\" ] || echo missing >> \"$TMP/mv.log\""
	echo 'exec mv "$@"'
} > "$TMP/mv"
chmod 755 "$TMP/mv"
MV_FAKE="$TMP/mv" launch
[ ! -s "$TMP/mv.log" ] || fail "System/launch_frontend.sh was missing during the swap"
[ "$(cat "$TMP/card/System/slot")" = new ] || fail "the swap through a logging mv did not finish"

setup
stage
manifest
{
	echo '#!/bin/sh'
	echo 'case "$*" in *System.new/slot*) exit 1 ;; esac'
	echo 'exec mv "$@"'
} > "$TMP/mv"
chmod 755 "$TMP/mv"
MV_FAKE="$TMP/mv" launch
grep -q "UPDATE FAILED" "$TMP/splash.log" 2>/dev/null || fail "a failed move showed no UPDATE FAILED toast"
[ -f "$TMP/card/System.new/.manifest" ] || fail "a failed swap threw the staging folder away"
[ "$(cat "$TMP/card/System/slot")" = old ] || fail "a failed swap changed slot"
tail -1 "$TMP/card/Logs/slot-session.log" | grep -q "exec $TMP/card/System/slot" \
	|| fail "a failed swap did not go on to start slot"

# slotPlus 3.4: the version an update replaces is kept in System.previous.
setup
stage
echo old > "$TMP/card/System/a.txt"
echo stale > "$TMP/card/System/stale.txt"
echo new > "$TMP/card/System.new/a.txt"
manifest a.txt
launch
P="$TMP/card/System.previous"
[ "$(cat "$TMP/card/System/slot")" = new ] || fail "the update was not applied"
[ "$(cat "$P/slot" 2>/dev/null)" = old ] || fail "the old slot was not kept"
[ -f "$P/launch_frontend.sh" ] || fail "the old launcher was not kept"
[ "$(cat "$P/a.txt" 2>/dev/null)" = old ] || fail "a replaced file was not kept"
[ "$(cat "$P/stale.txt" 2>/dev/null)" = stale ] || fail "a file the release dropped was not kept"
[ ! -e "$TMP/card/System/stale.txt" ] || fail "a file the release dropped stayed in System"
[ "$(cat "$TMP/card/Cache/update.unproven" 2>/dev/null)" = 1 ] \
	|| fail "the new version's first start was not counted"

# The next update clears the last one kept; one the power cut short keeps it.
stage
echo older > "$P/only-before.txt"
manifest
launch
[ ! -e "$P/only-before.txt" ] || fail "an old System.previous outlived the next update"
[ "$(cat "$P/slot" 2>/dev/null)" = old ] || fail "the update before was not kept"
stage
: > "$TMP/card/System.new/.applying"
echo kept > "$P/half.txt"
manifest
launch
[ "$(cat "$P/half.txt" 2>/dev/null)" = kept ] || fail "a resumed update threw away what it had kept"

# A new version that never reaches the shelf is counted, then put back.
setup
mkdir -p "$TMP/card/Cache" "$TMP/card/System.previous"
echo new > "$TMP/card/System/slot"
cp "$SCRIPT" "$TMP/card/System/launch_frontend.sh"
echo old > "$TMP/card/System.previous/slot"
cp "$SCRIPT" "$TMP/card/System.previous/launch_frontend.sh"
: > "$TMP/card/System.previous/led.sh"
: > "$TMP/card/System.previous/lid.sh"
echo 1 > "$TMP/card/Cache/update.unproven"
launch
[ "$(cat "$TMP/card/Cache/update.unproven")" = 2 ] || fail "a second start was not counted"
[ "$(cat "$TMP/card/System/slot")" = new ] || fail "went back too soon"
launch
rm -f "$TMP/splash.log"
launch
[ "$(cat "$TMP/card/System/slot")" = old ] || fail "a version that never started was kept"
[ ! -e "$TMP/card/System.previous" ] || fail "System.previous was left after going back"
[ ! -e "$TMP/card/System.failed" ] || fail "the failed version was left on the card"
[ -e "$TMP/card/Cache/update.rolledback" ] || fail "slot was not told it went back"
[ ! -e "$TMP/card/Cache/update.unproven" ] || fail "the old version's starts were counted"
grep -q "RESTORING LAST VERSION" "$TMP/splash.log" 2>/dev/null || fail "going back showed no pill"

# With nothing kept, there's nothing to go back to: it only counts.
setup
mkdir -p "$TMP/card/Cache"
echo 3 > "$TMP/card/Cache/update.unproven"
echo new > "$TMP/card/System/slot"
launch
[ "$(cat "$TMP/card/System/slot")" = new ] || fail "went back to nothing"
[ "$(cat "$TMP/card/Cache/update.unproven")" = 4 ] || fail "starts were not counted"

setup
rm -f "$TMP/link.log"
printf 'echo "$*" >> "%s"\n' "$TMP/link.log" > "$TMP/card/System/slotlink.sh"
launch
[ ! -e "$TMP/link.log" ] || fail "tore down WiFi no earlier run left up"
: > "$TMP/run/slotwifi.on"
launch
grep -qx "wifi stop" "$TMP/link.log" 2>/dev/null || fail "WiFi left up by a crashed run was not torn down"

# The GKD 350H Ultra on BasedOS: no LED or lid loops, BasedOS's splash called its own way, and no
# boot logo written to the H700's partition.
GKD_NAME=BASEOS_TARGET
gkd_launch() {
	env "$GKD_NAME=gkd350hultra" SLOT_ROOT="$TMP/card" AGS_RUN="$TMP/run" AGS_SPLASH="$TMP/splash" \
		AGS_DEBUGFS="$TMP/debug" AGS_MOUNT="$TMP/mount" AGS_HOLD=0 AGS_LOADER="$TMP/loader" AGS_MV="${MV_FAKE:-mv}" AGS_SYNC="$TMP/sync" \
		sh "$SCRIPT" 2>/dev/null || true
}

setup
rm -f "$TMP/started.log" "$TMP/slot.log"
printf 'echo led >> "%s"\n' "$TMP/started.log" > "$TMP/card/System/led.sh"
printf 'echo lid >> "%s"\n' "$TMP/started.log" > "$TMP/card/System/lid.sh"
mkdir -p "$TMP/card/Config" "$TMP/card/Cache"
echo mine > "$TMP/card/Config/bootlogo.bmp"
gkd_launch
sleep 0.2
[ ! -e "$TMP/started.log" ] || fail "the GKD started the H700's LED or lid loop: $(cat "$TMP/started.log")"
grep -q -- "--install-bootlogo" "$TMP/slot.log" 2>/dev/null && fail "the GKD wrote a boot logo"
grep -q "exec $TMP/card/System/slot" "$TMP/card/Logs/slot-session.log" || fail "the GKD did not start slot"

# BasedOS leaves debugfs unmounted, and the GKD's jack is read from it; mounted once only.
printf '#!/bin/sh\necho "mount $*" >> "%s"\n' "$TMP/mount.log" > "$TMP/mount"
chmod +x "$TMP/mount"
rm -f "$TMP/mount.log"
mkdir -p "$TMP/debug"
gkd_launch
grep -q "mount -t debugfs debugfs $TMP/debug" "$TMP/mount.log" 2>/dev/null \
	|| fail "the GKD did not mount debugfs for the jack: $(cat "$TMP/mount.log" 2>/dev/null)"
rm -f "$TMP/mount.log"
: > "$TMP/debug/gpio"
gkd_launch
[ ! -e "$TMP/mount.log" ] || fail "debugfs was mounted again over itself"

# The GKD's panel turns the other way to the one BasedOS's 270 suggests; a SLOT_ROTATE the player
# set still wins.
printf '#!/bin/sh\necho "rotate=$SLOT_ROTATE sleep=$DSOS_SLEEP basedos_off=$BASEDOS_DRM_ROTATE_DISABLE" >> "%s"\n' "$TMP/env.log" > "$TMP/loader"
rm -f "$TMP/env.log"
gkd_launch
grep -q "rotate=ccw sleep=$TMP/card/System/gkd_sleep.sh" "$TMP/env.log" \
	|| fail "the GKD was not started turned the other way with its sleep: $(cat "$TMP/env.log" 2>/dev/null)"
# Newer BasedOS: its own names, and its own turn, which slot asks it to leave off.
rm -f "$TMP/env.log"
GKD_NAME=BASEDOS_TARGET
gkd_launch
GKD_NAME=BASEOS_TARGET
grep -q "rotate=ccw sleep=$TMP/card/System/gkd_sleep.sh basedos_off=1" "$TMP/env.log" \
	|| fail "the GKD was not known by newer BasedOS's names, or left turned twice: $(cat "$TMP/env.log" 2>/dev/null)"
rm -f "$TMP/env.log"
SLOT_ROTATE=cw gkd_launch
grep -q "rotate=cw " "$TMP/env.log" || fail "a SLOT_ROTATE the player set was overridden"
rm -f "$TMP/env.log"
SLOT_ROOT="$TMP/card" AGS_RUN="$TMP/run" AGS_SPLASH="$TMP/splash" AGS_HOLD=0 AGS_LOADER="$TMP/loader" \
	AGS_SYNC="$TMP/sync" sh "$SCRIPT" 2>/dev/null || true
grep -q "rotate= sleep= basedos_off=$" "$TMP/env.log" || fail "the H700 was given the GKD's turn or sleep: $(cat "$TMP/env.log")"
printf '#!/bin/sh\necho "$*" >> "%s"\n' "$TMP/slot.log" > "$TMP/loader"

stage
manifest
gkd_launch
grep -qx "UPDATING SLOT" "$TMP/splash.log" 2>/dev/null \
	|| fail "the GKD's splash was not given the message alone: $(cat "$TMP/splash.log" 2>/dev/null)"

# Config/trace also points armGBA's Wireless Adapter trace at Logs, keeping the last one.
printf '#!/bin/sh\necho "rfu=$ARMGBA_RFU_TRACE" >> "%s"\n' "$TMP/env.log" > "$TMP/envloader"
chmod 755 "$TMP/envloader"
trace_launch() {
	rm -f "$TMP/env.log"
	SLOT_ROOT="$TMP/card" AGS_RUN="$TMP/run" AGS_SPLASH="$TMP/splash" AGS_HOLD=0 \
		AGS_LOADER="$TMP/envloader" AGS_SYNC="$TMP/sync" sh "$SCRIPT" 2>/dev/null || true
}
setup
mkdir -p "$TMP/card/Config" "$TMP/card/Logs"
: > "$TMP/card/Config/trace"
echo "last session" > "$TMP/card/Logs/rfu-trace.log"
trace_launch
grep -qx "rfu=$TMP/card/Logs/rfu-trace.log" "$TMP/env.log" || fail "trace on did not name armGBA's trace: $(cat "$TMP/env.log")"
[ "$(cat "$TMP/card/Logs/rfu-trace.log.1" 2>/dev/null)" = "last session" ] || fail "the last adapter trace was not kept"
rm -f "$TMP/card/Config/trace"
trace_launch
grep -qx "rfu=" "$TMP/env.log" || fail "trace off still named armGBA's trace: $(cat "$TMP/env.log")"

echo "launch: all passed"
