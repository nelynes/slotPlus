#!/bin/sh
# Build DSperate's libretro core (Nintendo DS) for the device.
#
# Two pinned sources: dsperate-lr, the libretro wrapper (thwonp/dsperate-lr),
# and the DSperate commit it pins as its submodule (beebono/DSperate). Both are
# GPL-3.0. DSperate's own CMake builds its core library, then the wrapper links
# against it, as dsperate-lr's build.sh does. The wrapper's patches onto
# DSperate are applied first.
#
# Built natively in the bullseye box the other cores use, so it runs on the
# device's libraries. The Vulkan presenter, SDL and headless frontends, tests,
# RetroAchievements and Wi-Fi are left out: the core needs none of them.
#
# PGO: DSperate commits a profile for each GCC it is tuned with (pgo/aarch64*,
# 10.5, 12.4 and 13.3). GCC reads a profile made by the same major.minor only,
# and bullseye's own is 10.2, so DSPERATE_GCC can name another GCC's prefix
# (task toolchain:gcc13 builds 13.3 into /opt/gcc-13.3, against bullseye's
# glibc, so the core still loads on the device); its C++ runtime is linked in.
# A profile whose GCC matches is used with our flags (-mcpu=cortex-a53, which
# DSperate's fingerprint counts but which changes no function's control flow:
# all of them keep their profile); otherwise the build goes without.
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

device_tune="-mcpu=cortex-a53"

# Our patches onto DSperate itself: these beside the script for the pinned
# DSperate, next/ for the newer one built beside it (DSPERATE_PATCHES=next).
# The wrapper-* patches go onto either wrapper, unless the patch set has its own (v46/).
ds_patches="$here${DSPERATE_PATCHES:+/$DSPERATE_PATCHES}"

# Every patch of ours this build applies: DSperate's, then the wrapper's.
our_patches() {
	for p in "$ds_patches"/*.patch; do
		[ -e "$p" ] || continue
		case "$(basename "$p")" in wrapper-*) continue ;; esac
		echo "$p"
	done
	# A patch set with wrapper patches of its own (v46/, for the 4.6 wrapper, whose thread layout
	# moved our wrapper patches' context) uses those; the others take the ones beside this script.
	wrappers="$here"
	for p in "$ds_patches"/wrapper-*.patch; do
		[ -e "$p" ] && wrappers="$ds_patches"
	done
	for p in "$wrappers"/wrapper-*.patch; do
		[ -e "$p" ] && echo "$p"
	done
}

usage() {
	echo "usage: $0 stamp LR_COMMIT DS_COMMIT | build LR_COMMIT DS_COMMIT LR_TARBALL DS_TARBALL WORKDIR OUT" >&2
	exit 2
}

sha256() {
	if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
		cut -d' ' -f1
}

# Run one step of the build, its output kept in WORK/NAME.log. A failing step
# prints the end of its log, and posts it as an error annotation when this runs
# in GitHub Actions, where the job's own log is long and hard to search.
step() {
	name="$1"
	shift
	if ! "$@" >"$work/$name.log" 2>&1; then
		echo "dsperate: $name failed; the end of its log:" >&2
		tail -n 40 "$work/$name.log" >&2
		if [ -n "${GITHUB_ACTIONS:-}" ]; then
			printf '::error title=DSperate %s failed::%s\n' "$name" \
				"$(tail -n 25 "$work/$name.log" | sed 's/%/%25/g' | awk '{printf "%s%%0A", $0}')"
		fi
		exit 1
	fi
}

stamp() {
	echo "commit=$1"
	echo "source=https://github.com/thwonp/dsperate-lr/archive/$1.tar.gz"
	echo "dsperate_commit=$2"
	echo "dsperate_source=https://github.com/beebono/DSperate/archive/$2.tar.gz"
	echo "recipe=cmake DSperate (dsperate_core, its PGO profile when the GCC matches, Vulkan off) then the wrapper"
	echo "device_tune=$device_tune"
	for p in $(our_patches); do
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

# The profile directory under PGO (DSperate's pgo/) made by the same GCC
# major.minor as VERSION, the default profile first; nothing if none was.
pgo_profile() {
	want="$(echo "$2" | cut -d. -f1-2)"
	for dir in "$1/aarch64" "$1"/aarch64-gcc*; do
		[ -f "$dir/MANIFEST" ] || continue
		made="$(grep '^compiler ' "$dir/MANIFEST" | cut -d' ' -f2 | cut -d. -f1-2)"
		if [ "$made" = "$want" ]; then
			echo "$dir"
			return
		fi
	done
}

build() {
	lr_commit="$1" ds_commit="$2" lr_tarball="$3" ds_tarball="$4" work="$5" out="$6"

	rm -rf "$work"
	mkdir -p "$work"
	# Absolute, as patch -d and the CMake trees move into the sources.
	work="$(cd "$work" && pwd)"
	lr="$work/dsperate-lr-$lr_commit"
	ds="$work/DSperate-$ds_commit"
	step unpack-wrapper tar -xzf "$lr_tarball" -C "$work"
	step unpack-dsperate tar -xzf "$ds_tarball" -C "$work"
	for f in "$lr/CMakeLists.txt" "$ds/CMakeLists.txt"; do
		if [ ! -f "$f" ]; then
			echo "missing $f: the tarballs are not dsperate-lr-$lr_commit and DSperate-$ds_commit" >&2
			exit 1
		fi
	done
	# The wrapper expects DSperate as its DSperate/ submodule.
	rm -rf "$lr/DSperate"
	mv "$ds" "$lr/DSperate"

	# The wrapper's own fixes onto DSperate, then any of ours.
	# The wrapper's own patches go onto DSperate, and so do ours, bar the
	# ones named wrapper-*, which go onto the wrapper itself.
	for p in "$lr"/patches/*.patch $(our_patches); do
		[ -e "$p" ] || continue
		case "$(basename "$p")" in
		# The wrapper's patch to DSperate's PGO fingerprint (made for v3.3.0, which v3.4
		# rewrote) is not needed: the build writes its own fingerprint into the profile.
		*pgo-fingerprint*) continue ;;
		esac
		case "$(basename "$p")" in
		wrapper-*) into="$lr" ;;
		*) into="$lr/DSperate" ;;
		esac
		step "patch-$(basename "$p" .patch)" patch -d "$into" -p1 --forward -i "$p"
	done

	cc=cc cxx=c++ runtime=""
	if [ -n "${DSPERATE_GCC:-}" ]; then
		cc="$DSPERATE_GCC/bin/gcc" cxx="$DSPERATE_GCC/bin/g++"
		# Its libstdc++ is newer than the device's: linked in, and kept to
		# the core (the only exports are retro_*).
		runtime="-static-libstdc++ -static-libgcc -Wl,--exclude-libs,ALL"
	fi
	export CC="$cc" CXX="$cxx"
	echo "dsperate: $("$cxx" --version | head -1), $(cmake --version | head -1)"

	configure() {
		step "configure-dsperate$1" cmake -S "$lr/DSperate" -B "$work/ds-build" \
			-DCMAKE_BUILD_TYPE=Release \
			-DCMAKE_PROJECT_INCLUDE="$lr/cmake/dsperate-pic.cmake" \
			-DDSPERATE_PGO="$2" -DDSPERATE_PGO_DIR="$work/pgo" \
			-DDSPERATE_TUNE="$device_tune" \
			-DDSPERATE_TESTS=OFF -DDSPERATE_HEADLESS=OFF -DDSPERATE_SDL=OFF \
			-DDSPERATE_WAYLAND=OFF -DDSPERATE_VULKAN=OFF \
			-DDSPERATE_CHEEVOS=OFF -DDSPERATE_NET=OFF
	}
	configure "" OFF
	profile="$(pgo_profile "$lr/DSperate/pgo" "$("$cxx" -dumpfullversion)")"
	if [ -n "$profile" ]; then
		cp -R "$profile" "$work/pgo"
		fingerprint="$(cat "$work/ds-build/pgo-fingerprint")"
		sed -i "s/^fingerprint .*/fingerprint $fingerprint/" "$work/pgo/MANIFEST"
		configure -pgo use
		echo "dsperate: PGO profile pgo/$(basename "$profile") ($(grep '^compiler ' "$profile/MANIFEST" | cut -d' ' -f2-))"
	else
		echo "dsperate: no PGO profile for GCC $("$cxx" -dumpfullversion), built without"
	fi
	step build-dsperate cmake --build "$work/ds-build" --target dsperate_core \
		-j"$(getconf _NPROCESSORS_ONLN)"
	if [ -n "$profile" ]; then
		echo "dsperate: $(grep -c 'control flow of function' "$work/build-dsperate.log" || true) functions lost their profile"
	fi

	step configure-wrapper cmake -S "$lr" -B "$work/lr-build" \
		-DCMAKE_BUILD_TYPE=Release -DDSPERATE_BUILD="$work/ds-build" \
		-DCMAKE_SHARED_LINKER_FLAGS="$runtime"
	step build-wrapper cmake --build "$work/lr-build" -j"$(getconf _NPROCESSORS_ONLN)"

	mkdir -p "$(dirname "$out")"
	strip --strip-unneeded -o "$out" "$work/lr-build/dsperate_libretro.so"
	stamp "$lr_commit" "$ds_commit" >"$out.meta"
}

case "${1:-}" in
stamp)
	[ $# -eq 3 ] && [ -n "$2" ] && [ -n "$3" ] || usage
	stamp "$2" "$3"
	;;
build)
	[ $# -eq 7 ] || usage
	build "$2" "$3" "$4" "$5" "$6" "$7"
	;;
*)
	usage
	;;
esac
