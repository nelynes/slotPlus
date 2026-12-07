#!/bin/sh
# slotPlus 3.3: the player's own PICO-8, then slot again.
#
#   run.sh SLOT ROOT splore -- SLOT'S ARGUMENTS
#
# Slot becomes this script (`pico8_native::hand_off`) once it has saved everything, so BaseOS,
# which starts slot and starts it again when it stops, sees nothing stop. PICO-8 runs with:
#   - the SDL2 beside this script (lib/): BaseOS has no 64-bit SDL2, and this one draws through
#     the Mali driver's framebuffer, as slot does;
#   - the handheld's buttons laid out for SDL as PICO-8 expects them;
#   - wget beside this script first on its PATH, which hands Splore's downloads to slot itself,
#     as BaseOS's wget has no HTTPS;
#   - Saves/PICO8 as its home (config, cart data, Splore's downloads), shared with fake-08.
# Slot watches for Menu meanwhile (`slot --pico8-guard`): held, it ends PICO-8. Then this script
# becomes slot again, which brings the carts played in Splore onto the shelf.

slot=$1
root=$2
what=$3
shift 3
[ "${1:-}" = "--" ] && shift

here=$root/System/pico8
home=$root/Saves/PICO8
log=$root/Logs/pico8.log
mkdir -p "$home/carts" "$home/desktop" "$root/Logs"

back() {
	exec "$slot" "$@"
}

bin=$root/Bios/pico8_64
if [ ! -f "$bin" ] || [ ! -f "$root/Bios/pico8.dat" ]; then
	echo "slot: pico8: Bios/pico8_64 or Bios/pico8.dat is missing" >&2
	back "$@"
fi
# PICO-8 reads pico8.dat from beside itself. A card that won't run programs gets both copied
# to memory first.
if [ ! -x "$bin" ]; then
	tmp=/tmp/slot-pico8
	mkdir -p "$tmp"
	cp "$bin" "$root/Bios/pico8.dat" "$tmp/" && chmod +x "$tmp/pico8_64" && bin=$tmp/pico8_64
fi

case $what in
splore)
	set -- -splore "$@"
	;;
*)
	echo "slot: pico8: nothing to run for '$what'" >&2
	back "$@"
	;;
esac

echo "slot: pico8: $what, $(date)" >>"$log"
# Splore writes a scratch Splore.png into its root while it works, so its root is PICO-8's own
# carts folder, not the shelf's.
LD_LIBRARY_PATH="$here/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
PATH="$here:$PATH" \
SLOT_EXE="$slot" \
SDL_VIDEODRIVER=mali \
SDL_AUDIODRIVER=alsa \
SDL_GAMECONTROLLERCONFIG="19000000010000000100000000010000,ANBERNIC-keys,a:b0,b:b1,y:b2,x:b3,leftshoulder:b4,rightshoulder:b5,back:b6,start:b7,lefttrigger:b9,righttrigger:b10,dpup:h0.1,dpright:h0.2,dpdown:h0.4,dpleft:h0.8,platform:Linux," \
	"$bin" -home "$home" -root_path "$home/carts" -desktop "$home/desktop" \
	-joystick 0 -pixel_perfect 1 "$1" >>"$log" 2>&1 &
pico8=$!
"$slot" --pico8-guard "$pico8" &
guard=$!
wait "$pico8"
echo "slot: pico8: ended ($?)" >>"$log"
kill "$guard" 2>/dev/null
wait "$guard" 2>/dev/null
shift
back "$@"
