#!/bin/sh
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

device_cflags="-flto=auto"

usage() {
	echo "usage: $0 stamp COMMIT | build COMMIT WORKDIR OUT | android-stamp COMMIT | build-android COMMIT WORKDIR OUT" >&2
	exit 2
}

sha256() {
	if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
		cut -d' ' -f1
}

stamp() {
	echo "commit=$1"
	echo "source=https://github.com/libretro/mgba/tree/$1"
	echo "device_cflags=$device_cflags"
	for p in "$here"/*.patch; do
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

# Puts mGBA's source at COMMIT in SRC, clean. SRC sits inside slot's own checkout, so git must never
# go looking above it: with a broken SRC/.git it would clean and check out over slot instead.
checkout() {
	mkdir -p "$2"
	repo="$(cd "$2" && pwd -P)"
	export GIT_CEILING_DIRECTORIES="$(dirname "$repo")"
	if [ "$(git -C "$repo" rev-parse --absolute-git-dir 2>/dev/null)" != "$repo/.git" ]; then
		rm -rf "$repo"
		git init -q "$repo"
	fi
	git -C "$repo" cat-file -e "$1^{commit}" 2>/dev/null ||
		git -C "$repo" fetch -q --depth 1 https://github.com/libretro/mgba "$1"
	git -C "$repo" checkout -q --force --detach "$1"
	git -C "$repo" clean -q -fdx
}

build() {
	commit="$1" work="$2" out="$3"
	src="$work/mgba"
	obj="$work/build"

	if ! command -v cmake >/dev/null 2>&1; then
		if command -v apt-get >/dev/null 2>&1; then
			sed -i '/bullseye-security/d' /etc/apt/sources.list
			apt-get -o Acquire::Check-Valid-Until=false update -qq
			apt-get install -y -qq --no-install-recommends cmake >/dev/null
		else
			echo "building mGBA needs cmake: brew install cmake" >&2
			exit 1
		fi
	fi

	checkout "$commit" "$src"
	for p in "$here"/*.patch; do
		git -C "$src" apply "$p"
	done

	cflags=""
	if [ "$(uname -s)-$(uname -m)" = "Linux-aarch64" ]; then
		cflags="$device_cflags"
	fi
	cmake -S "$src" -B "$obj" -DLIBMGBA_ONLY=ON -DBUILD_LIBRETRO=ON -DCMAKE_BUILD_TYPE=Release \
		-DCMAKE_C_FLAGS="$cflags" >/dev/null
	cmake --build "$obj" --target mgba_libretro --parallel "$(getconf _NPROCESSORS_ONLN)" >/dev/null

	for ext in dylib so; do
		if [ -f "$obj/mgba_libretro.$ext" ]; then
			mkdir -p "$(dirname "$out")"
			cp "$obj/mgba_libretro.$ext" "$out"
			stamp "$commit" >"$out.meta"
			return
		fi
	done
	echo "cmake finished without producing mgba_libretro" >&2
	exit 1
}

android_stamp() {
	stamp "$1"
	echo "recipe=cmake android.toolchain.cmake ANDROID_ABI=arm64-v8a ANDROID_PLATFORM=android-31"
}

build_android() {
	commit="$1" work="$2" out="$3"
	src="$work/mgba"
	obj="$work/build-android"

	checkout "$commit" "$src"
	for p in "$here"/*.patch; do
		git -C "$src" apply "$p"
	done

	rm -rf "$obj"
	cmake -S "$src" -B "$obj" -DLIBMGBA_ONLY=ON -DBUILD_LIBRETRO=ON -DCMAKE_BUILD_TYPE=Release \
		-DCMAKE_TOOLCHAIN_FILE="$ANDROID_NDK/build/cmake/android.toolchain.cmake" \
		-DANDROID_ABI=arm64-v8a -DANDROID_PLATFORM=android-31 >/dev/null
	cmake --build "$obj" --target mgba_libretro --parallel "$(getconf _NPROCESSORS_ONLN)" >/dev/null

	mkdir -p "$(dirname "$out")"
	cp "$obj/mgba_libretro.so" "$out"
	android_stamp "$commit" >"$out.meta"
}

case "${1:-}" in
stamp)
	[ $# -eq 2 ] && [ -n "$2" ] || usage
	stamp "$2"
	;;
build)
	[ $# -eq 4 ] && [ -n "$2" ] && [ -n "$3" ] && [ -n "$4" ] || usage
	build "$2" "$3" "$4"
	;;
android-stamp)
	[ $# -eq 2 ] && [ -n "$2" ] || usage
	android_stamp "$2"
	;;
build-android)
	[ $# -eq 4 ] && [ -n "$2" ] && [ -n "$3" ] && [ -n "$4" ] || usage
	build_android "$2" "$3" "$4"
	;;
*)
	usage
	;;
esac
