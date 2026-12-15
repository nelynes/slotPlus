#!/bin/sh
# slotPlus (GKD): PicoDrive, the Master System, Genesis / Mega Drive and 32X core, built from its
# pinned source and its five pinned git submodules (GitHub's archives leave submodules out), as
# plorpOS pins them (libretro/picodrive 1890c29). `assemble` puts the six archives together as
# one source tarball, which ships beside the core as its corresponding source; `build` builds the
# libretro core from that.
#
# On aarch64 PicoDrive's makefile takes its C cores for the 68000 (FAME) and the Z80 (CZ80) and
# its aarch64 recompiler for the 32X's two SH-2s. Cyclone (ARM32 assembly) is carried in the
# source but not built. Tuned for the GKD's Cortex-A72s; still ARMv8.0, so it runs on the A53s.
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

device_cflags="-mcpu=cortex-a72"

# path in the tree : GitHub repository, in the order the commits are given
modules="cpu/cyclone:irixxxx/cyclone68000
pico/cd/libchdr:irixxxx/libchdr
pico/sound/emu2413:digital-sound-antiques/emu2413
platform/common/dr_libs:mackron/dr_libs
platform/libpicofe:irixxxx/libpicofe"

usage() {
	echo "usage: $0 stamp COMMITS | assemble COMMITS ARCHIVE_DIR OUT | build COMMITS TARBALL WORKDIR OUT" >&2
	echo "  COMMITS is PICODRIVE:CYCLONE:LIBCHDR:EMU2413:DR_LIBS:LIBPICOFE" >&2
	echo "  ARCHIVE_DIR holds picodrive.tar.gz and one <repository name>.tar.gz per submodule" >&2
	exit 2
}

sha256() {
	if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
		cut -d' ' -f1
}

# The n-th (from 1) of the colon-separated commits.
nth() {
	echo "$1" | cut -d: -f"$2"
}

check() {
	[ "$(echo "$1" | tr -cd : | wc -c)" -eq 5 ] || usage
	pd="$(nth "$1" 1)"
	[ -n "$pd" ] || usage
}

stamp() {
	check "$1"
	echo "commit=$pd"
	echo "source=https://github.com/libretro/picodrive/archive/$pd.tar.gz"
	i=2
	echo "$modules" | while IFS=: read -r path repo; do
		echo "module=$path $repo $(nth "$1" "$i")"
		i=$((i + 1))
	done
	echo "recipe=make -f Makefile.libretro platform=unix"
	echo "device_cflags=$device_cflags"
	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

# The URLs to fetch, one "file url" per line, for the taskfile.
urls() {
	check "$1"
	echo "picodrive.tar.gz https://github.com/libretro/picodrive/archive/$pd.tar.gz"
	i=2
	echo "$modules" | while IFS=: read -r path repo; do
		echo "${repo#*/}.tar.gz https://github.com/$repo/archive/$(nth "$1" "$i").tar.gz"
		i=$((i + 1))
	done
}

assemble() {
	check "$1"
	dir="$2" out="$3"
	work="$(mktemp -d)"
	trap 'rm -rf "$work"' EXIT
	tar -xzf "$dir/picodrive.tar.gz" -C "$work"
	src="$work/picodrive-$pd"
	if [ ! -f "$src/Makefile.libretro" ]; then
		echo "$dir/picodrive.tar.gz does not hold picodrive-$pd/" >&2
		exit 1
	fi
	i=2
	echo "$modules" | while IFS=: read -r path repo; do
		name="${repo#*/}"
		commit="$(nth "$1" "$i")"
		tar -xzf "$dir/$name.tar.gz" -C "$work"
		if [ ! -d "$work/$name-$commit" ]; then
			echo "$dir/$name.tar.gz does not hold $name-$commit/" >&2
			exit 1
		fi
		rm -rf "${src:?}/$path"
		mv "$work/$name-$commit" "$src/$path"
		i=$((i + 1))
	done
	tar -C "$work" -cf - "picodrive-$pd" | gzip -n >"$out"
}

build() {
	check "$1"
	tarball="$2" work="$3" out="$4"

	rm -rf "$work"
	mkdir -p "$work"
	tar -xzf "$tarball" -C "$work"
	src="$work/picodrive-$pd"
	if [ ! -f "$src/pico/sound/emu2413/emu2413.c" ]; then
		echo "$tarball does not hold picodrive-$pd/ with its submodules" >&2
		exit 1
	fi

	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		patch -p1 --batch --forward -d "$src" <"$p"
	done

	cflags=""
	[ "$(uname -m)" = aarch64 ] && cflags="$device_cflags"
	CFLAGS="$cflags" make -s -C "$src" -f Makefile.libretro platform=unix -j"$(nproc 2>/dev/null || echo 2)"

	cp "$src/picodrive_libretro.so" "$out"
	stamp "$1" >"$out.meta"
}

case "${1:-}" in
stamp) [ $# -eq 2 ] || usage; stamp "$2" ;;
urls) [ $# -eq 2 ] || usage; urls "$2" ;;
assemble) [ $# -eq 4 ] || usage; assemble "$2" "$3" "$4" ;;
build) [ $# -eq 5 ] || usage; build "$2" "$3" "$4" "$5" ;;
*) usage ;;
esac
