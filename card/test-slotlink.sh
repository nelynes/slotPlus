#!/bin/sh
set -eu

HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/System/slotlink.sh"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
FAILS=0

fail() {
	echo "FAIL: $*"
	FAILS=$((FAILS + 1))
}

make_fake() {
	name="$1"
	out="$2"
	shift 2
	{
		echo '#!/bin/sh'
		echo "printf '%s\\n' \"\$*\" >> \"$out\""
		for line in "$@"; do echo "$line"; done
		echo 'exit 0'
	} > "$TMP/bin/$name"
	chmod 755 "$TMP/bin/$name"
}

reset() {
	rm -rf "$TMP/bt" "$TMP/net" "$TMP/run" "$TMP/ctrl" "$TMP"/*.log "$TMP/bin"
	mkdir -p "$TMP/net/wlan0" "$TMP/net/wlan1" "$TMP/run" "$TMP/ctrl" "$TMP/modules" "$TMP/bin"
	: > "$TMP/modules/8821cs.ko"
	if [ "$1" = yes ]; then
		echo "8821cs 2863104 0 - Live 0x0" > "$TMP/proc-modules"
	else
		: > "$TMP/proc-modules"
	fi
	make_fake wpa_cli "$TMP/cli.log" 'case "$*" in *ping*) echo PONG; exit 0;; esac' 'echo "wpa_state=${FAKE_STATE:-COMPLETED}"'
	make_fake wpa_supplicant "$TMP/sup.log"
	make_fake ip "$TMP/ip.log"
	make_fake rfkill "$TMP/rfkill.log"
	make_fake insmod "$TMP/mod.log"
	make_fake legacy "$TMP/legacy.log"
	make_fake udhcpc "$TMP/dhcp.log"
	make_fake rtk_hciattach "$TMP/hciattach.log"
	make_fake hciconfig "$TMP/hciconfig.log"
	make_fake killall "$TMP/killall.log" "rm -f '$TMP/stray'"
	make_fake pidof "$TMP/pidof.log" "[ -e '$TMP/stray' ] || exit 1"
	rm -f "$TMP/stray"
	echo 02:11:22:33:44:55 > "$TMP/net/wlan1/address"
	mkdir -p "$TMP/bt/hci0"
	printf 'network={\n\tssid="Home"\n\tpsk="hunter22"\n}\n' > "$TMP/wifi.conf"
}

run() {
	shift
	PATH="$TMP/bin:$PATH" \
		AGS_MODULES="$TMP/modules" AGS_NET_SYS="$TMP/net" AGS_RUN="$TMP/run" \
		AGS_CTRL_DIR="$TMP/ctrl" AGS_PROC_MODULES="$TMP/proc-modules" \
		AGS_WPA_SUPPLICANT="$TMP/bin/wpa_supplicant" AGS_WPA_CLI="$TMP/bin/wpa_cli" \
		AGS_IP="$TMP/bin/ip" AGS_INSMOD="$TMP/bin/insmod" AGS_UDHCPC="$TMP/bin/udhcpc" \
		AGS_RFKILL="$TMP/bin/rfkill" AGS_RTK_HCIATTACH="$TMP/bin/rtk_hciattach" \
		AGS_HCICONFIG="$TMP/bin/hciconfig" AGS_BT_SYS="$TMP/bt" AGS_LINK_TRACE="$TMP/trace.log" \
		AGS_PIDOF="$TMP/bin/pidof" AGS_KILLALL="$TMP/bin/killall" \
		AGS_LINK_WAIT_S="${WAIT_S:-1}" AGS_LINK_PIN_WAIT_S="${WAIT_S:-1}" \
		sh "$SCRIPT" "$@"
}

reset yes
run absent link host && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "host exited $rc"
grep -q 'ap_scan=2' "$TMP/run/slotlink-ap.conf" || fail "host AP scans before starting"
grep -E -q '^(5180|5200|5220|5240|5745|5765|5785|5805|5825) ..:..:..:..:..:..$' "$TMP/run/slotlink.ap" || fail "host wrote no channel and BSSID"
ap_freq=$(cut -d' ' -f1 "$TMP/run/slotlink.ap")
grep -q "frequency=$ap_freq\$" "$TMP/run/slotlink-ap.conf" || fail "host AP not on the published channel"
grep -q ' 02:11:22:33:44:55$' "$TMP/run/slotlink.ap" || fail "host published the wrong BSSID"
grep -q 'mode=2' "$TMP/run/slotlink-ap.conf" || fail "host config is not an AP"
grep -q 'addr add 10.42.0.1/24 dev wlan1' "$TMP/ip.log" || fail "host not addressed"
[ -f "$TMP/run/slotlink.session" ] || fail "host left no session mark"

reset yes
export FAKE_STATE=SCANNING
run absent link host && rc=0 || rc=$?
unset FAKE_STATE
[ "$rc" = 1 ] || fail "dead AP exited $rc, want 1"
grep -q 'addr add' "$TMP/ip.log" 2>/dev/null && fail "dead AP was addressed"

grep -q 'host: wlan1 never came up' "$TMP/trace.log" || fail "dead AP left no reason in the trace"

reset yes
rm -rf "$TMP/net/wlan1"
run absent link host && rc=0 || rc=$?
[ "$rc" = 1 ] || fail "host with no wlan1 exited $rc, want 1"
grep -q 'host: no wlan1, interfaces: wlan0' "$TMP/trace.log" || fail "a missing wlan1 left no reason in the trace"

reset yes
make_fake wpa_supplicant "$TMP/sup.log" 'echo "nl80211: AP mode not supported" >&2' 'exit 1'
run absent link host && rc=0 || rc=$?
[ "$rc" = 1 ] || fail "host with a failing supplicant exited $rc, want 1"
grep -q 'host: wpa_supplicant failed: nl80211: AP mode not supported' "$TMP/trace.log" \
	|| fail "a failing supplicant left no reason in the trace"

reset yes
echo 'slotlink: 1.00 join: asked' > "$TMP/trace.log"
echo 'the first attempt' >> "$TMP/trace.log"
for n in 1 2 3 4; do run absent link host >/dev/null; done
grep -q 'the first attempt' "$TMP/trace.log" || fail "four new links dropped the first of five attempts"
run absent link host >/dev/null
grep -q 'the first attempt' "$TMP/trace.log" && fail "a sixth link kept the oldest attempt"
[ "$(grep -c 'host: asked' "$TMP/trace.log")" = 5 ] || fail "the trace does not hold the last five attempts"
[ "$(grep -c 'host: addressed' "$TMP/trace.log")" = 5 ] || fail "a kept attempt lost its lines"

reset yes
rm -rf "$TMP/net/wlan0"
run absent link join 5180 02:11:22:33:44:55 && rc=0 || rc=$?
[ "$rc" = 1 ] || fail "join with no wlan0 exited $rc, want 1"
grep -q 'join: no wlan0' "$TMP/trace.log" || fail "a missing wlan0 left no reason in the trace"

reset yes
run absent link join 5180 02:11:22:33:44:55 && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "join exited $rc"
grep -q 'bssid=02:11:22:33:44:55' "$TMP/run/slotlink-sta.conf" || fail "join not pinned to the BSSID"
grep -q 'scan_freq=5180' "$TMP/run/slotlink-sta.conf" || fail "join not pinned to the channel"
grep -q 'freq_list=5180' "$TMP/run/slotlink-sta.conf" || fail "join has no freq_list"
grep -q 'addr add 10.42.0.2/24 dev wlan0' "$TMP/ip.log" || fail "join not addressed"

reset yes
export FAKE_STATE=SCANNING
run absent link join 5180 02:11:22:33:44:55 && rc=0 || rc=$?
unset FAKE_STATE
[ "$rc" = 3 ] || fail "join with no host exited $rc, want 3"
[ "$(grep -c -- '-i wlan0' "$TMP/sup.log")" = 1 ] || fail "join did not make exactly one attempt"

reset yes
run absent link join && rc=0 || rc=$?
[ "$rc" = 2 ] || fail "join with no arguments exited $rc, want 2"

reset yes
run absent link join 5180 02:11:22:33:44:55 >/dev/null
run absent link host >/dev/null
run absent link down && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "down exited $rc"
for f in slotlink.ap slotlink-ap.conf slotlink-sta.conf slotlink.session; do
	[ -e "$TMP/run/$f" ] && fail "down left $f"
done

reset yes
run absent link cool && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "cool exited $rc"
[ -e "$TMP/mod.log" ] && fail "cool touched the driver"

reset no
run absent link warm >/dev/null || true
[ -e "$TMP/mod.log" ] && fail "insmod on BaseOS"

reset yes
make_fake wpa_cli "$TMP/cli.log" 'sleep 0.3' 'echo "wpa_state=SCANNING"'
t0=$(date +%s)
run absent link join 5180 02:11:22:33:44:55 >/dev/null && rc=0 || rc=$?
t1=$(date +%s)
[ "$rc" = 3 ] || fail "slow join exited $rc, want 3"
[ $((t1 - t0)) -le 4 ] || fail "a 2 s join took $((t1 - t0)) s with a slow wpa_cli"

reset yes
run absent wifi start "$TMP/wifi.conf" >/dev/null
: > "$TMP/cli.log"
run absent link host >/dev/null || true
grep -q terminate "$TMP/cli.log" || fail "a link left the wifi supplicant on wlan0"
[ ! -e "$TMP/run/slotwifi.on" ] || fail "a link left the wifi mark"

reset yes
run absent wifi start "$TMP/wifi.conf" >/dev/null
run absent link join 5180 02:11:22:33:44:55 >/dev/null
: > "$TMP/cli.log"
: > "$TMP/ip.log"
run absent wifi stop && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "wifi stop during a link exited $rc"
grep -q terminate "$TMP/cli.log" && fail "a late wifi stop took the link's supplicant down"
grep -q 'addr flush dev wlan0' "$TMP/ip.log" && fail "a late wifi stop flushed the link's address"

reset yes
: > "$TMP/cli.log"
run absent wifi stop && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "wifi stop with nothing up exited $rc"
grep -q terminate "$TMP/cli.log" && fail "wifi stop with nothing up touched wlan0"

reset yes
run absent wifi start "$TMP/wifi.conf" && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "wifi start exited $rc"
grep -q -- "-i wlan0 -c $TMP/wifi.conf" "$TMP/sup.log" || fail "wifi start did not start the supplicant on the conf"
grep -q 'unblock wifi' "$TMP/rfkill.log" || fail "wifi start did not unblock wifi"
grep -q 'link set wlan0 up' "$TMP/ip.log" || fail "wifi start did not raise wlan0"

reset yes
run absent wifi start "$TMP/no-such.conf" && rc=0 || rc=$?
[ "$rc" = 3 ] || fail "wifi start with no conf exited $rc, want 3"
[ ! -e "$TMP/sup.log" ] || fail "wifi start with no conf started the supplicant"

reset yes
rmdir "$TMP/net/wlan0"
run absent wifi start "$TMP/wifi.conf" && rc=0 || rc=$?
[ "$rc" = 3 ] || fail "wifi start with no wlan0 exited $rc, want 3"
[ ! -e "$TMP/sup.log" ] || fail "wifi start with no wlan0 started the supplicant"

reset yes
run absent wifi start "$TMP/wifi.conf" >/dev/null
run absent wifi stop && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "wifi stop exited $rc"
grep -q terminate "$TMP/cli.log" || fail "wifi stop left the supplicant running"
grep -q 'addr flush dev wlan0' "$TMP/ip.log" || fail "wifi stop kept wlan0's address"

reset yes
run absent wifi start "$TMP/wifi.conf" >/dev/null
run absent wifi off && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "wifi off exited $rc"
grep -q terminate "$TMP/cli.log" || fail "wifi off left the supplicant running"
grep -q 'link set wlan0 down' "$TMP/ip.log" || fail "wifi off left wlan0 up"
grep -q 'block wifi' "$TMP/rfkill.log" || fail "wifi off did not block wifi"

# A supplicant that doesn't answer leaves its socket, which goes; but by the time wpa_cli gives up
# a new one may have put its own there, which stays.
reset yes
: > "$TMP/run/slotwifi.on"
: > "$TMP/ctrl/wlan0"
make_fake wpa_cli "$TMP/cli.log" 'exit 1'
run absent wifi stop
[ ! -e "$TMP/ctrl/wlan0" ] || fail "a stale socket was kept"
: > "$TMP/run/slotwifi.on"
: > "$TMP/ctrl/wlan0"
make_fake wpa_cli "$TMP/cli.log" ": > '$TMP/ctrl/new'; mv '$TMP/ctrl/new' '$TMP/ctrl/wlan0'; exit 1"
run absent wifi stop
[ -e "$TMP/ctrl/wlan0" ] || fail "a new supplicant's socket was removed for the old one's"

reset yes
: > "$TMP/stray"
run absent wifi start "$TMP/wifi.conf"
[ -e "$TMP/stray" ] || fail "the H700's other supplicant was killed"

reset yes
run absent bt up && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "bt up exited $rc"
grep -q 'unblock bluetooth' "$TMP/rfkill.log" || fail "bt up did not unblock bluetooth"
grep -q 'hci0 up' "$TMP/hciconfig.log" || fail "bt up did not raise hci0"
grep -q 'ttyS1 rtk_h5' "$TMP/hciattach.log" || fail "bt up did not attach the controller"

reset yes
run absent bt down && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "bt down exited $rc"
grep -q 'hci0 down' "$TMP/hciconfig.log" || fail "bt down did not lower hci0"
grep -q 'block bluetooth' "$TMP/rfkill.log" || fail "bt down did not block bluetooth"

# The GKD: Bluetooth attached by BasedOS's command (a fake patchram that makes hci0), radios
# unblocked through sysfs, no rfkill tool and no rtk_hciattach; wext beside nl80211; no hosting.
gkd() {
	BASEOS_TARGET=gkd350hultra AGS_BT_CONF="$TMP/bt.conf" AGS_RFKILL_SYS="$TMP/rfkill" \
		AGS_GKD_BT_WAIT=8 run "$@"
}
# The same on BasedOS from 0.0.1-pre.10 on, which names itself in BASEDOS_TARGET.
gkd_newer() {
	BASEDOS_TARGET=gkd350hultra AGS_BT_CONF="$TMP/bt.conf" AGS_RFKILL_SYS="$TMP/rfkill" \
		AGS_GKD_BT_WAIT=8 run "$@"
}
gkd_reset() {
	reset no
	rm -rf "$TMP/bt/hci0" "$TMP/rfkill"
	mkdir -p "$TMP/rfkill/rfkill0" "$TMP/rfkill/rfkill1"
	echo wlan > "$TMP/rfkill/rfkill0/type"
	echo 1 > "$TMP/rfkill/rfkill0/soft"
	echo bluetooth > "$TMP/rfkill/rfkill1/type"
	echo 1 > "$TMP/rfkill/rfkill1/soft"
	make_fake patchram "$TMP/patchram.log" "mkdir -p '$TMP/bt/hci0'" 'exec sleep 30'
	echo "BT_ATTACH=\"$TMP/bin/patchram --enable_hci --baudrate 1500000 /dev/ttyS4\"" > "$TMP/bt.conf"
}

gkd_reset
gkd absent bt up && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "GKD bt up exited $rc"
grep -q 'enable_hci --baudrate 1500000 /dev/ttyS4' "$TMP/patchram.log" || fail "GKD bt up did not attach with BasedOS's command"
[ "$(cat "$TMP/rfkill/rfkill1/soft")" = 0 ] || fail "GKD bt up left Bluetooth blocked"
[ "$(cat "$TMP/rfkill/rfkill0/soft")" = 1 ] || fail "GKD bt up unblocked Wi-Fi too"
grep -q 'hci0 up' "$TMP/hciconfig.log" || fail "GKD bt up did not raise hci0"
[ ! -e "$TMP/hciattach.log" ] || fail "GKD bt up ran the H700's rtk_hciattach"
gkd absent bt up && rc=0 || rc=$?
[ "$(grep -c . "$TMP/patchram.log")" = 1 ] || fail "GKD bt up attached a second time"
gkd absent bt down && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "GKD bt down exited $rc"
grep -q 'hci0 down' "$TMP/hciconfig.log" || fail "GKD bt down did not lower hci0"
[ "$(cat "$TMP/rfkill/rfkill1/soft")" = 1 ] || fail "GKD bt down left Bluetooth unblocked"
[ ! -f "$TMP/run/slotbt.pid" ] || fail "GKD bt down kept the attach"
gkd_reset
gkd_newer absent bt up && rc=0 || rc=$?
[ "$rc" = 0 ] && [ -e "$TMP/patchram.log" ] || fail "newer BasedOS's GKD was not known: bt up exited $rc"
gkd_newer absent bt down

gkd_reset
mkdir -p "$TMP/bt/hci0"
gkd absent bt up >/dev/null && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "GKD bt up with BasedOS's Bluetooth already on exited $rc"
[ ! -e "$TMP/patchram.log" ] || fail "GKD bt up attached over BasedOS's own attach"
gkd absent bt down
[ "$(cat "$TMP/rfkill/rfkill1/soft")" = 0 ] || fail "GKD bt down blocked BasedOS's own Bluetooth"

gkd_reset
rm -f "$TMP/bt.conf"
gkd absent bt up && rc=0 || rc=$?
[ "$rc" = 1 ] || fail "GKD bt up with no attach exited $rc, want 1"
grep -q 'no attach' "$TMP/trace.log" || fail "GKD bt up did not say why"

gkd_reset
gkd absent link join 5180 02:aa:bb:cc:dd:ee >/dev/null && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "GKD join exited $rc"
grep -q -- '-i wlan0 .*-Dnl80211,wext' "$TMP/sup.log" || fail "GKD join did not offer wext: $(cat "$TMP/sup.log")"
gkd absent link host && rc=0 || rc=$?
[ "$rc" = 1 ] || fail "GKD host exited $rc, want 1"
grep -q 'host from the other handheld' "$TMP/trace.log" || fail "GKD host did not say why"
[ ! -f "$TMP/run/slotlink.session" ] || fail "GKD host left a session mark"

reset yes
run absent link join 5180 02:aa:bb:cc:dd:ee >/dev/null
grep -q -- '-Dnl80211$' "$TMP/sup.log" || fail "the H700's join changed driver: $(cat "$TMP/sup.log")"

gkd_reset
: > "$TMP/stray"
gkd absent wifi start "$TMP/wifi.conf" && rc=0 || rc=$?
[ "$rc" = 0 ] || fail "GKD wifi start past a stray supplicant exited $rc"
[ ! -e "$TMP/stray" ] || fail "GKD wifi start left a stray supplicant"
grep -q "wifi.conf" "$TMP/sup.log" || fail "GKD wifi start did not start its own supplicant"
gkd_reset
gkd absent wifi start "$TMP/wifi.conf"
[ ! -e "$TMP/killall.log" ] || fail "GKD wifi start killed with no stray"

reset yes
run absent link sideways 2>/dev/null && rc=0 || rc=$?
[ "$rc" = 2 ] || fail "bad verb exited $rc, want 2"

if [ "$FAILS" -eq 0 ]; then
	echo "slotlink: all passed"
else
	echo "slotlink: $FAILS failed"
	exit 1
fi
