#!/bin/sh
# slotPlus (GKD): build the snes9x2010 core (SNES, Satellaview) from its pinned source,
# as cores/fceumm does. Its licence is snes9x's own (non-commercial, source shipped beside it).
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

device_cflags="-mcpu=cortex-a53"

usage() {
        echo "usage: $0 stamp COMMIT | build COMMIT TARBALL WORKDIR OUT" >&2
        exit 2
}

sha256() {
        if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
                cut -d' ' -f1
}

stamp() {
        echo "commit=$1"
        echo "source=https://github.com/libretro/snes9x2010/archive/$1.tar.gz"
        echo "recipe=make -f Makefile.libretro platform=unix"
        echo "device_cflags=$device_cflags"
        for p in "$here"/*.patch; do
                [ -e "$p" ] || continue
                echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
        done
}

build() {
        commit="$1" tarball="$2" work="$3" out="$4"
        src="$work/snes9x2010-$commit"

        rm -rf "$work"
        mkdir -p "$work"
        tar -xzf "$tarball" -C "$work"
        if [ ! -f "$src/Makefile.libretro" ]; then
                echo "$tarball does not hold snes9x2010-$commit/Makefile.libretro" >&2
                exit 1
        fi

        for p in "$here"/*.patch; do
                [ -e "$p" ] || continue
                git -C "$src" apply -p1 "$p"
        done

        CFLAGS="$device_cflags" CXXFLAGS="$device_cflags" make -C "$src" -f Makefile.libretro platform=unix \
                GIT_VERSION="$(printf %s "$commit" | cut -c1-7)" \
                -j"$(getconf _NPROCESSORS_ONLN)"

        mkdir -p "$(dirname "$out")"
        cp "$src/snes9x2010_libretro.so" "$out"
        stamp "$commit" >"$out.meta"
}

case "${1:-}" in
stamp)
        [ $# -eq 2 ] && [ -n "$2" ] || usage
        stamp "$2"
        ;;
build)
        [ $# -eq 5 ] && [ -n "$2" ] && [ -n "$3" ] && [ -n "$4" ] && [ -n "$5" ] || usage
        build "$2" "$3" "$4" "$5"
        ;;
*)
        usage
        ;;
esac