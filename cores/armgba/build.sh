#!/bin/sh
# slotPlus 3.3: armGBA, the third Game Boy Advance core, built for the H700 from a pinned
# MagnominusGit/armGBA release. The source archive ships beside it as its GPL-2.0 section
# 3(a) corresponding source (armGBA is GPL-2.0 as a whole; its own code is MPL-2.0).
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
	echo "source=https://github.com/MagnominusGit/armGBA/archive/$1.tar.gz"
	echo "recipe=cmake --target armgba_libretro, Release"
	echo "device_cflags=$device_cflags"
	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

build() {
	commit="$1" tarball="$2" work="$3" out="$4"

	rm -rf "$work"
	mkdir -p "$work"
	tar -xzf "$tarball" -C "$work"
	# Upstream renamed armGBA to arqGBA; GitHub's archive folder follows the current name.
	src=""
	for name in armGBA arqGBA; do
		[ -f "$work/$name-$commit/CMakeLists.txt" ] && src="$work/$name-$commit"
	done
	if [ -z "$src" ]; then
		echo "$tarball does not hold armGBA-$commit/ or arqGBA-$commit/CMakeLists.txt" >&2
		exit 1
	fi

	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		patch -p1 --batch --forward -d "$src" <"$p"
	done

	CFLAGS="$device_cflags" CXXFLAGS="$device_cflags" \
		cmake -S "$src" -B "$work/build" -DCMAKE_BUILD_TYPE=Release
	cmake --build "$work/build" --target armgba_libretro -j"$(getconf _NPROCESSORS_ONLN)"

	mkdir -p "$(dirname "$out")"
	cp "$work/build/armgba_libretro.so" "$out"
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
