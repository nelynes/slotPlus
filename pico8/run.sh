#!/bin/sh
# slotPlus 3.3: the player's own PICO-8, then slot again.
#
#   run.sh LOADER SLOT ROOT splore|splore-fill -- SLOT'S ARGUMENTS
#   run.sh LOADER SLOT ROOT cart|cart-fill CART -- SLOT'S ARGUMENTS
#
# Splore, or one cart from the shelf (picked to play on PICO-8 on its board), with PICO-8's
# screen 3x or at the panel's full height.
#
# LOADER is the dynamic loader BaseOS starts slot through (`ld-linux-aarch64.so.1 SLOT ...`), or
# empty when slot runs by itself; slot is started again, and asked to watch and fetch, the same
# way.
#
# Slot becomes this script (`pico8_native::hand_off`) once it has saved everything, so BaseOS,
# which starts slot and starts it again when it stops, sees nothing stop. PICO-8 runs with:
#   - the SDL2 beside this script (lib/): BaseOS has no 64-bit SDL2, and this one draws through
#     the Mali driver's framebuffer, as slot does;
#   - the handheld's buttons laid out for SDL as PICO-8 expects them;
#   - wget beside this script first on its PATH, which hands Splore's downloads to slot itself,
#     as BaseOS's wget has no HTTPS;
#   - Saves/PICO8 as its home (config, cart data, Splore's downloads), shared with fake-08.
# Slot watches the buttons PICO-8 leaves alone meanwhile (`slot --pico8-guard`): Menu ends
# PICO-8, Power and the lid sleep and wake the handheld (holding Power turns it off), and the
# volume keys set PICO-8's volume. Then this script becomes slot again, which brings the carts
# played in Splore onto the shelf.

loader=$1
slot=$2
root=$3
what=$4
shift 4
cart=
case $what in
cart | cart-fill)
	cart=$1
	shift
	;;
esac
[ "${1:-}" = "--" ] && shift

here=$root/System/pico8
home=$root/Saves/PICO8
log=$root/Logs/pico8.log
mkdir -p "$home/carts" "$home/desktop" "$root/Logs"

run_slot() {
	if [ -n "$loader" ]; then "$loader" "$slot" "$@"; else "$slot" "$@"; fi
}

back() {
	if [ -n "$loader" ]; then exec "$loader" "$slot" "$@"; else exec "$slot" "$@"; fi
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

# The panel is 720x480. Integer: PICO-8's 128 pixels at 3x, 384 square in the middle. Fill
# (picked on the Splore cart's board): the panel's full height, 480 square in the middle, at
# 3.75x. There PICO-8 first draws its pixels a whole 4x (512, hard-edged), then smooths that
# down to 480, so every pixel comes out the same size, with a soft edge only where it has to:
# what slot's Shimmerless does for fake-08's carts.
screen="-pixel_perfect 1"
fill="-pixel_perfect 0 -preblit_scale 4 -draw_rect 120,0,480,480"
case $what in
splore) run=-splore ;;
splore-fill) run=-splore screen=$fill ;;
cart) run=-run ;;
cart-fill) run=-run screen=$fill ;;
*)
	echo "slot: pico8: nothing to run for '$what'" >&2
	back "$@"
	;;
esac

# PICO-8 plays at slot's volume, and the volume keys move it (slot --pico8-guard): through a
# softvol of slotPlus's own in front of the usual output, from an .asoundrc in a home of its
# own (PICO-8 keeps everything else in -home). If that won't open, PICO-8 plays as before.
sound=/tmp/slot-pico8-home
mkdir -p "$sound"
cat >"$sound/.asoundrc" <<'EOF'
pcm.slotplus {
	type softvol
	slave.pcm "default"
	control {
		name "slotPlus PICO-8 Volume"
		card 0
	}
	min_dB -60.0
	max_dB 0.0
	resolution 256
}
EOF
if HOME=$sound run_slot --pico8-sound "$root" >>"$log" 2>&1; then
	export AUDIODEV=plug:slotplus
fi

echo "slot: pico8: $what, $(date)" >>"$log"
# Splore writes a scratch Splore.png into its root while it works, so its root is PICO-8's own
# carts folder, not the shelf's.
HOME=$sound \
LD_LIBRARY_PATH="$here/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
PATH="$here:$PATH" \
SLOT_EXE="$slot" \
SLOT_LOADER="$loader" \
SDL_VIDEODRIVER=mali \
SDL_AUDIODRIVER=alsa \
SDL_GAMECONTROLLERCONFIG="19000000010000000100000000010000,ANBERNIC-keys,a:b0,b:b1,y:b2,x:b3,leftshoulder:b4,rightshoulder:b5,back:b6,start:b7,lefttrigger:b9,righttrigger:b10,dpup:h0.1,dpright:h0.2,dpdown:h0.4,dpleft:h0.8,platform:Linux," \
	"$bin" -home "$home" -root_path "$home/carts" -desktop "$home/desktop" \
	-joystick 0 $screen $run ${cart:+"$cart"} >>"$log" 2>&1 &
pico8=$!
run_slot --pico8-guard "$pico8" "$root" >>"$log" 2>&1 &
guard=$!
wait "$pico8"
echo "slot: pico8: ended ($?)" >>"$log"
kill "$guard" 2>/dev/null
wait "$guard" 2>/dev/null
back "$@"
