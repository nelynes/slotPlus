#!/bin/sh
# armGBA, now called arqGBA, from a pinned release. It is GPL-2.0 as a whole; its own code is MPL-2.0.
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

device_cflags="-mcpu=cortex-a53"

usage() {
	echo "usage: $0 stamp COMMIT | build COMMIT TARBALL WORKDIR OUT | android-stamp COMMIT | build-android COMMIT TARBALL WORKDIR OUT" >&2
	exit 2
}

sha256() {
	if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
		cut -d' ' -f1
}

stamp() {
	echo "commit=$1"
	echo "source=https://github.com/Arqulation/arqGBA/archive/$1.tar.gz"
	echo "recipe=cmake --target armgba_libretro, Release"
	echo "device_cflags=$device_cflags"
	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

# Unpacks TARBALL in WORKDIR, patched, and leaves its folder in $src.
unpack() {
	commit="$1" tarball="$2" work="$3"

	rm -rf "$work"
	mkdir -p "$work"
	tar -xzf "$tarball" -C "$work"
	# GitHub names the archive's folder after the repository's name of the day.
	src=""
	for name in arqGBA armGBA; do
		[ -f "$work/$name-$commit/CMakeLists.txt" ] && src="$work/$name-$commit"
	done
	if [ -z "$src" ]; then
		echo "$tarball does not hold arqGBA-$commit/CMakeLists.txt" >&2
		exit 1
	fi

	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		patch -p1 --batch --forward -d "$src" <"$p"
	done
}

build() {
	unpack "$1" "$2" "$3"
	out="$4"

	CFLAGS="$device_cflags" CXXFLAGS="$device_cflags" \
		cmake -S "$src" -B "$work/build" -DCMAKE_BUILD_TYPE=Release
	cmake --build "$work/build" --target armgba_libretro -j"$(getconf _NPROCESSORS_ONLN)"

	mkdir -p "$(dirname "$out")"
	cp "$work/build/armgba_libretro.so" "$out"
	stamp "$commit" >"$out.meta"
}

android_stamp() {
	echo "commit=$1"
	echo "source=https://github.com/Arqulation/arqGBA/archive/$1.tar.gz"
	echo "recipe=cmake --target armgba_libretro, Release, ndk arm64-v8a android-31"
	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

build_android() {
	unpack "$1" "$2" "$3"
	out="$4"

	cmake -S "$src" -B "$work/build" -DCMAKE_BUILD_TYPE=Release \
		-DCMAKE_TOOLCHAIN_FILE="$ANDROID_NDK/build/cmake/android.toolchain.cmake" \
		-DANDROID_ABI=arm64-v8a -DANDROID_PLATFORM=android-31 >/dev/null
	cmake --build "$work/build" --target armgba_libretro -j"$(getconf _NPROCESSORS_ONLN)" >/dev/null

	mkdir -p "$(dirname "$out")"
	cp "$work/build/armgba_libretro_android.so" "$out"
	android_stamp "$commit" >"$out.meta"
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
android-stamp)
	[ $# -eq 2 ] && [ -n "$2" ] || usage
	android_stamp "$2"
	;;
build-android)
	[ $# -eq 5 ] && [ -n "$2" ] && [ -n "$3" ] && [ -n "$4" ] && [ -n "$5" ] || usage
	build_android "$2" "$3" "$4" "$5"
	;;
*)
	usage
	;;
esac
