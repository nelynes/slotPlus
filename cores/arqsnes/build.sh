#!/bin/sh
# slotPlus (GKD): arqSNES, a second Super Nintendo core beside Snes9x, built from its pinned
# source and its pinned Arqulators (the shared library arqSNES takes as a git submodule, which
# GitHub's archives leave out). `assemble` puts the two archives together as one source tarball,
# which ships beside the core as its GPL-2.0 corresponding source; `build` builds the libretro
# core from that.
#
# Built without its GPU renderer (ARQ_SNES_GPU off): slot takes software frames. Tuned for the
# GKD's Cortex-A72s; the result is still ARMv8.0 and runs on the A53s.
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

device_cflags="-mcpu=cortex-a72"

usage() {
	echo "usage: $0 stamp COMMITS | assemble COMMITS ARQSNES_TAR ARQULATORS_TAR OUT | build COMMITS TARBALL WORKDIR OUT" >&2
	echo "  COMMITS is ARQSNES_COMMIT:ARQULATORS_COMMIT" >&2
	exit 2
}

sha256() {
	if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
		cut -d' ' -f1
}

split() {
	snes="${1%%:*}"
	arq="${1#*:}"
	[ -n "$snes" ] && [ -n "$arq" ] && [ "$snes" != "$1" ] || usage
}

stamp() {
	split "$1"
	echo "commit=$snes"
	echo "arqulators=$arq"
	echo "source=https://github.com/Arqulation/arqSNES/archive/$snes.tar.gz"
	echo "source=https://github.com/Arqulation/Arqulators/archive/$arq.tar.gz"
	echo "recipe=cmake -DARQ_SNES_GPU=OFF --target arq_snes_libretro, Release"
	echo "device_cflags=$device_cflags"
	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

assemble() {
	split "$1"
	snes_tar="$2" arq_tar="$3" out="$4"
	work="$(mktemp -d)"
	trap 'rm -rf "$work"' EXIT
	tar -xzf "$snes_tar" -C "$work"
	tar -xzf "$arq_tar" -C "$work"
	src="$work/arqSNES-$snes"
	if [ ! -f "$src/CMakeLists.txt" ] || [ ! -f "$work/Arqulators-$arq/CMakeLists.txt" ]; then
		echo "the archives do not hold arqSNES-$snes/ and Arqulators-$arq/" >&2
		exit 1
	fi
	rm -rf "$src/arqulators"
	mv "$work/Arqulators-$arq" "$src/arqulators"
	tar -C "$work" -cf - "arqSNES-$snes" | gzip -n >"$out"
}

build() {
	split "$1"
	tarball="$2" work="$3" out="$4"

	rm -rf "$work"
	mkdir -p "$work"
	tar -xzf "$tarball" -C "$work"
	src="$work/arqSNES-$snes"
	if [ ! -f "$src/arqulators/CMakeLists.txt" ]; then
		echo "$tarball does not hold arqSNES-$snes/ with arqulators/" >&2
		exit 1
	fi

	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		patch -p1 --batch --forward -d "$src" <"$p"
	done

	# The tuning is the device's; a build on another machine (a test on a PC) goes without.
	flags=""
	case "$(uname -m)" in aarch64 | arm64) flags="$device_cflags" ;; esac
	CFLAGS="$flags" CXXFLAGS="$flags" \
		cmake -S "$src" -B "$work/build" -DCMAKE_BUILD_TYPE=Release \
		-DARQ_SNES_GPU=OFF
	cmake --build "$work/build" --target arq_snes_libretro -j"$(getconf _NPROCESSORS_ONLN)"

	mkdir -p "$(dirname "$out")"
	cp "$work/build/arq_snes_libretro.so" "$out"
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
