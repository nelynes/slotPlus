#!/bin/sh
# slotPlus (GKD): arqN64, the Nintendo 64 core, built from its pinned source and its pinned
# Arqulators (the shared library arqN64 takes as a git submodule, which GitHub's archives leave
# out). `assemble` puts the two archives together as one source tarball, which ships beside the
# core as its GPL-2.0 corresponding source; `build` builds the libretro core from that.
#
# Tuned for the GKD's Cortex-A72s (ARQ_N64_TUNE off, so arqN64's own A55 tuning doesn't apply); the
# result is still ARMv8.0 and runs on the A53s.
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

device_cflags="-mcpu=cortex-a72"

usage() {
	echo "usage: $0 stamp COMMITS | assemble COMMITS ARQN64_TAR ARQULATORS_TAR OUT | build COMMITS TARBALL WORKDIR OUT" >&2
	echo "  COMMITS is ARQN64_COMMIT:ARQULATORS_COMMIT" >&2
	exit 2
}

sha256() {
	if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
		cut -d' ' -f1
}

split() {
	n64="${1%%:*}"
	arq="${1#*:}"
	[ -n "$n64" ] && [ -n "$arq" ] && [ "$n64" != "$1" ] || usage
}

stamp() {
	split "$1"
	echo "commit=$n64"
	echo "arqulators=$arq"
	echo "source=https://github.com/Arqulation/arqN64/archive/$n64.tar.gz"
	echo "source=https://github.com/Arqulation/Arqulators/archive/$arq.tar.gz"
	echo "recipe=cmake -DARQ_N64_VULKAN=OFF -DARQ_N64_TUNE=OFF --target arq_n64_libretro, Release"
	echo "device_cflags=$device_cflags"
	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

assemble() {
	split "$1"
	n64_tar="$2" arq_tar="$3" out="$4"
	work="$(mktemp -d)"
	trap 'rm -rf "$work"' EXIT
	tar -xzf "$n64_tar" -C "$work"
	tar -xzf "$arq_tar" -C "$work"
	src="$work/arqN64-$n64"
	if [ ! -f "$src/CMakeLists.txt" ] || [ ! -f "$work/Arqulators-$arq/CMakeLists.txt" ]; then
		echo "the archives do not hold arqN64-$n64/ and Arqulators-$arq/" >&2
		exit 1
	fi
	rm -rf "$src/arqulators"
	mv "$work/Arqulators-$arq" "$src/arqulators"
	tar -C "$work" -cf - "arqN64-$n64" | gzip -n >"$out"
}

build() {
	split "$1"
	tarball="$2" work="$3" out="$4"

	rm -rf "$work"
	mkdir -p "$work"
	tar -xzf "$tarball" -C "$work"
	src="$work/arqN64-$n64"
	if [ ! -f "$src/arqulators/CMakeLists.txt" ]; then
		echo "$tarball does not hold arqN64-$n64/ with arqulators/" >&2
		exit 1
	fi

	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		patch -p1 --batch --forward -d "$src" <"$p"
	done

	CFLAGS="$device_cflags" CXXFLAGS="$device_cflags" \
		cmake -S "$src" -B "$work/build" -DCMAKE_BUILD_TYPE=Release \
		-DARQ_N64_VULKAN=OFF -DARQ_N64_TUNE=OFF
	cmake --build "$work/build" --target arq_n64_libretro -j"$(getconf _NPROCESSORS_ONLN)"

	mkdir -p "$(dirname "$out")"
	cp "$work/build/arq_n64_libretro.so" "$out"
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
