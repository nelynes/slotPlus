#!/bin/sh
# PokeDaisy's three libretro cores for the PokeDaisy shelf:
#   pokedaisy_gba_libretro.so  Game Boy Advance, on armGBA
#   pokedaisy_gbc_libretro.so  Game Boy and Game Boy Color, on mGBA
#   pokedaisy_ds_libretro.so   Nintendo DS, on DSperate (slotPlus 3.4), through the dsperate-lr
#                              wrapper PokeDaisy pins (DSperate 3.3.0), as plorpOS builds it
# All three come from one source tree: PokeDaisy at a pinned commit with the submodules that
# commit pins (mGBA, armGBA, zlib, dsperate-lr and its DSperate). GitLab's archives leave
# submodules out, so `fetch` clones it (slotPlus 3.4; before, four archives were put together)
# and packs one tarball, which ships beside the cores as their corresponding source (GPL-3.0,
# with PokeDaisy's NOTICE). Then `build` builds the cores from that tarball alone.
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

device_cflags="-mcpu=cortex-a53"

repo="${POKEDAISY_REPO:-https://gitlab.com/pokedaisy/pokedaisy.git}"

# The submodules the three cores build from. armGBA's own (its Armulators app) is left out.
submodules="third_party/mgba third_party/armgba third_party/zlib third_party/dsperate-lr"

# What `fetch` leaves out of PokeDaisy's tree: the other platforms' ports and apps, its website,
# server, docs and test fixtures. Everything else is kept, as the libretro cores build from code
# spread across it (1.7.1 moved much of it into shared/ and 3ds/host/). Of the Android app only
# its C++ and the Kotlin tables the DS core's companion data is generated from are kept, and of
# third_party only the submodules the cores build from.
drop="app third_party iosApp macos n3ds n3dsrf switch vita wii windows website server ui-preview test-fixtures docs gradle gradlew native-capture"
keep_app="app/src/main/cpp app/src/main/kotlin"

usage() {
	echo "usage: $0 stamp COMMIT | fetch COMMIT OUT | build COMMIT TARBALL WORKDIR OUTDIR" >&2
	exit 2
}

sha256() {
	if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
		cut -d' ' -f1
}

stamp() {
	echo "commit=$1"
	echo "source=$repo ($1, with its submodules: $submodules)"
	echo "recipe=cmake libretro (pokedaisy_gbc_libretro), libretro/armgba (pokedaisy_gba_libretro) and linux/libretro-ds (pokedaisy_ds_libretro), Release"
	echo "device_cflags=$device_cflags"
	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

# Run one step, its output kept in WORK/NAME.log; a failing step prints the end of it, and posts
# it as an error annotation in GitHub Actions, whose own log is long.
step() {
	name="$1"
	shift
	if ! "$@" >"$work/$name.log" 2>&1; then
		echo "pokedaisy: $name failed; the end of its log:" >&2
		tail -n 40 "$work/$name.log" >&2
		if [ -n "${GITHUB_ACTIONS:-}" ]; then
			printf '::error title=PokeDaisy %s failed::%s\n' "$name" \
				"$(tail -n 25 "$work/$name.log" | sed 's/%/%25/g' | awk '{printf "%s%%0A", $0}')"
		fi
		exit 1
	fi
}

fetch() {
	commit="$1" out="$2"
	work="$(mktemp -d)"
	trap 'rm -rf "$work"' EXIT
	git clone -q --filter=blob:none --no-checkout "$repo" "$work/clone"
	# The commit may be given short; older git (the bullseye box's 2.30) takes no
	# `--detach COMMIT`, and checking out a commit leaves the head detached anyway.
	# A commit, or a branch (`dev`, which is followed: its commit then goes in the source's
	# SLOTPLUS-SOURCE.txt). A commit not on any branch is reported with the branches' heads.
	if git -C "$work/clone" rev-parse -q --verify "$commit^{commit}" >/dev/null; then
		at="$commit"
	elif git -C "$work/clone" rev-parse -q --verify "origin/$commit^{commit}" >/dev/null; then
		at="origin/$commit"
	else
		echo "pokedaisy: $commit is not in $repo; its branches:" >&2
		git -C "$work/clone" branch -r -v --no-abbrev | head -20 >&2
		git -C "$work/clone" log --oneline -8 origin/dev >&2 || true
		exit 1
	fi
	git -C "$work/clone" -c advice.detachedHead=false checkout -q "$at"
	# shellcheck disable=SC2086
	git -C "$work/clone" submodule -q update --init --depth 1 $submodules ||
		git -C "$work/clone" submodule -q update --init $submodules
	git -C "$work/clone/third_party/dsperate-lr" submodule -q update --init --recursive
	tree="$work/pokedaisy"
	mkdir -p "$tree/third_party"
	for k in "$work/clone"/* "$work/clone"/.[!.]*; do
		[ -e "$k" ] || continue
		name="$(basename "$k")"
		case " $drop .git " in *" $name "*) continue ;; esac
		cp -R "$k" "$tree/$name"
	done
	for k in $keep_app; do
		[ -e "$work/clone/$k" ] || continue
		mkdir -p "$tree/$(dirname "$k")"
		cp -R "$work/clone/$k" "$tree/$k"
	done
	for s in $submodules; do
		cp -R "$work/clone/$s" "$tree/$s"
	done
	find "$tree" -name .git -prune -exec rm -rf {} +
	{
		stamp "$commit"
		echo "resolved=$(git -C "$work/clone" rev-parse HEAD) ($(git -C "$work/clone" log -1 --format='%cs %s'))"
		git -C "$work/clone" submodule status --recursive | sed 's/^/submodule=/'
	} >"$tree/SLOTPLUS-SOURCE.txt"
	cat "$tree/SLOTPLUS-SOURCE.txt"
	echo "top of the tree: $(cd "$work/clone" && ls | tr '\n' ' ')"
	echo "sizes kept:"
	(cd "$tree" && du -sk -- * third_party/* shared/* 2>/dev/null | sort -rn | head -30)
	(cd "$work" && tar --sort=name --owner=0 --group=0 --numeric-owner --mtime=@0 -cf - pokedaisy) |
		gzip -9n >"$out"
}

build() {
	tarball="$2" work="$3" out="$4"
	rm -rf "$work"
	mkdir -p "$work" "$out"
	work="$(cd "$work" && pwd)"
	tar -xzf "$tarball" -C "$work"
	src="$work/pokedaisy"
	for p in "$here"/*.patch; do
		[ -e "$p" ] || continue
		step "patch-$(basename "$p" .patch)" patch -d "$src" -p1 --forward --fuzz=3 -i "$p"
	done
	jobs="$(getconf _NPROCESSORS_ONLN)"
	export CFLAGS="$device_cflags" CXXFLAGS="$device_cflags"
	step configure-gbc cmake -S "$src/libretro" -B "$work/gbc" -DCMAKE_BUILD_TYPE=Release \
		-DCMAKE_POLICY_VERSION_MINIMUM=3.5
	step build-gbc cmake --build "$work/gbc" --target pokedaisy_gbc_libretro -j"$jobs"
	step configure-gba cmake -S "$src/libretro/armgba" -B "$work/gba" -DCMAKE_BUILD_TYPE=Release \
		-DCMAKE_POLICY_VERSION_MINIMUM=3.5
	step build-gba cmake --build "$work/gba" --target pokedaisy_gba_libretro -j"$jobs"
	# slotPlus 3.4: the DS core. Its companion's data header is generated by python3 at build time.
	step configure-ds cmake -S "$src/linux/libretro-ds" -B "$work/ds" -DCMAKE_BUILD_TYPE=Release \
		-DBUILD_TESTING=OFF -DCMAKE_POLICY_VERSION_MINIMUM=3.5
	step build-ds cmake --build "$work/ds" --target pokedaisy_ds_libretro -j"$jobs"
	cp "$work/gbc/pokedaisy_gbc_libretro.so" "$work/gba/pokedaisy_gba_libretro.so" "$out/"
	strip --strip-unneeded -o "$out/pokedaisy_ds_libretro.so" "$work/ds/pokedaisy_ds_libretro.so"
	stamp "$1" >"$out/pokedaisy_libretro.meta"
}

case "${1:-}" in
stamp)
	[ $# -eq 2 ] || usage
	stamp "$2"
	;;
fetch)
	[ $# -eq 3 ] || usage
	fetch "$2" "$3"
	;;
build)
	[ $# -eq 5 ] || usage
	build "$2" "$3" "$4" "$5"
	;;
*)
	usage
	;;
esac
