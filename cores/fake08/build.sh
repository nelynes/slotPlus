#!/bin/sh
# fake-08, the open PICO-8 player, as a libretro core for the PICO-8 shelf (slotPlus 3.3).
# Its Lua (z8lua) is a git submodule, which GitHub's archives leave out, so `assemble`
# puts the two archives together into the one source tarball that ships beside the core.
# The patches are plorpOS's: see the head of each.
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

device_cflags="-mcpu=cortex-a53"

usage() {
        echo "usage: $0 stamp FAKE08,Z8LUA | assemble FAKE08,Z8LUA FAKE08_TGZ Z8LUA_TGZ OUT_TGZ" >&2
        echo "       | build FAKE08,Z8LUA TARBALL WORKDIR OUT" >&2
        exit 2
}

sha256() {
        if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
                cut -d' ' -f1
}

split() {
        fake08="${1%%,*}"
        z8lua="${1#*,}"
        [ -n "$fake08" ] && [ -n "$z8lua" ] && [ "$fake08" != "$1" ] || usage
}

stamp() {
        split "$1"
        echo "commit=$fake08"
        echo "z8lua=$z8lua"
        echo "source=https://github.com/jtothebell/fake-08/archive/$fake08.tar.gz"
        echo "source=https://github.com/jtothebell/z8lua/archive/$z8lua.tar.gz"
        echo "recipe=make -C platform/libretro platform=unix"
        echo "device_cflags=$device_cflags"
        for p in "$here"/*.patch; do
                [ -e "$p" ] || continue
                echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
        done
}

assemble() {
        split "$1"
        work="$(mktemp -d)"
        trap 'rm -rf "$work"' EXIT
        tar -xzf "$2" -C "$work"
        tar -xzf "$3" -C "$work"
        top="$work/fake-08-$fake08"
        [ -f "$top/platform/libretro/Makefile" ] || { echo "no fake-08-$fake08 in $2" >&2; exit 1; }
        [ -f "$work/z8lua-$z8lua/lua.h" ] || { echo "no z8lua-$z8lua in $3" >&2; exit 1; }
        rm -rf "$top/libs/z8lua"
        mv "$work/z8lua-$z8lua" "$top/libs/z8lua"
        mv "$top" "$work/fake-08"
        stamp "$1" >"$work/fake-08/SLOTPLUS-SOURCE.txt"
        (cd "$work" && tar --sort=name --owner=0 --group=0 --numeric-owner --mtime=@0 -cf - fake-08) |
                gzip -9n >"$4"
}

build() {
        split "$1"
        tarball="$2" work="$3" out="$4"
        src="$work/fake-08"

        rm -rf "$work"
        mkdir -p "$work"
        tar -xzf "$tarball" -C "$work"
        [ -f "$src/platform/libretro/Makefile" ] || { echo "$tarball does not hold fake-08/" >&2; exit 1; }

        # The patches go on in order: load, states, bound-lua, stderr (each builds on the last),
        # then slotPlus's arm (overlapping memcpy and byte conversions on the device) and env
        # (z8lua's global fallback only for a local _ENV), and picker (no state of fake-08's
        # own cart picker), peek (a count for peek2 and peek4) and map (nil arguments keep their
        # defaults).
        for p in load states bound-lua stderr arm env picker peek map input; do
                (cd "$src" && patch -p1 --quiet <"$here/$p.patch")
        done

        # Through the environment: the Makefile appends its own flags to these.
        CFLAGS="$device_cflags" CXXFLAGS="$device_cflags" make -C "$src/platform/libretro" platform=unix \
                -j"$(getconf _NPROCESSORS_ONLN)"

        mkdir -p "$(dirname "$out")"
        cp "$src/platform/libretro/fake08_libretro.so" "$out"
        stamp "$1" >"$out.meta"
}

case "${1:-}" in
stamp)
        [ $# -eq 2 ] || usage
        stamp "$2"
        ;;
assemble)
        [ $# -eq 5 ] || usage
        assemble "$2" "$3" "$4" "$5"
        ;;
build)
        [ $# -eq 5 ] || usage
        build "$2" "$3" "$4" "$5"
        ;;
*)
        usage
        ;;
esac
