#!/bin/sh
# SDL2 for native PICO-8 on the H700 handhelds (slotPlus 3.3). The player's own pico8_64 links
# SDL2, and BaseOS has no aarch64 SDL2 at all, so one ships in System/pico8/lib. Built lean, as
# plorpOS builds its own: video through the Mali blob's fbdev EGL (plorpOS's "mali" driver,
# h700.patch), audio through ALSA (both loaded from the device at run time), Linux joystick and
# evdev input; nothing BaseOS doesn't have.
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

usage() {
        echo "usage: $0 stamp VERSION | build VERSION TARBALL WORKDIR OUT" >&2
        exit 2
}

sha256() {
        if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
                cut -d' ' -f1
}

stamp() {
        echo "version=$1"
        echo "source=https://github.com/libsdl-org/SDL/releases/download/release-$1/SDL2-$1.tar.gz"
        echo "recipe=cmake SDL_MALI=ON SDL_ALSA_SHARED=ON, no X11/Wayland/KMSDRM/Pulse/udev/D-Bus"
        echo "patch=h700.patch sha256:$(sha256 "$here/h700.patch")"
}

build() {
        version="$1" tarball="$2" work="$3" out="$4"
        src="$work/SDL2-$version"

        rm -rf "$work"
        mkdir -p "$work"
        tar -xzf "$tarball" -C "$work"
        [ -f "$src/CMakeLists.txt" ] || { echo "$tarball does not hold SDL2-$version/" >&2; exit 1; }
        (cd "$src" && patch -p1 --quiet <"$here/h700.patch")

        # ALSA's headers, to compile against; the library itself is the device's, loaded by name.
        if [ ! -f /usr/include/alsa/asoundlib.h ]; then
                apt-get -o Acquire::Check-Valid-Until=false update >/dev/null
                apt-get install -y --no-install-recommends libasound2-dev >/dev/null
        fi

        # SDL's own Khronos headers stand in for EGL's and GLES's, which the device provides.
        cmake -S "$src" -B "$work/build" -DCMAKE_BUILD_TYPE=Release \
                -DCMAKE_C_FLAGS="-mcpu=cortex-a53 -I$src/src/video/khronos" \
                -DSDL_STATIC=OFF -DSDL_TEST=OFF -DSDL_RPATH=OFF \
                -DSDL_MALI=ON -DSDL_OPENGLES=ON -DSDL_OPENGL=OFF -DSDL_X11=OFF -DSDL_WAYLAND=OFF \
                -DSDL_KMSDRM=OFF -DSDL_VIVANTE=OFF -DSDL_VULKAN=OFF -DSDL_DIRECTFB=OFF -DSDL_RPI=OFF \
                -DSDL_OFFSCREEN=OFF -DSDL_ALSA=ON -DSDL_ALSA_SHARED=ON -DSDL_PULSEAUDIO=OFF \
                -DSDL_PIPEWIRE=OFF -DSDL_JACK=OFF -DSDL_SNDIO=OFF -DSDL_OSS=OFF -DSDL_LIBSAMPLERATE=OFF \
                -DSDL_DBUS=OFF -DSDL_IBUS=OFF -DSDL_LIBUDEV=OFF -DSDL_HIDAPI=OFF
        grep -q "define SDL_VIDEO_DRIVER_MALI 1" "$work/build/include/SDL_config.h" \
                "$work/build/include-config-release/SDL2/SDL_config.h" 2>/dev/null ||
                { echo "SDL2 configured without the mali driver" >&2; exit 1; }
        cmake --build "$work/build" -j"$(getconf _NPROCESSORS_ONLN)"

        so="$(find "$work/build" -maxdepth 1 -name 'libSDL2-2.0.so.0.*' -type f | head -n 1)"
        [ -n "$so" ] || { echo "no libSDL2-2.0.so.0 built" >&2; exit 1; }
        mkdir -p "$(dirname "$out")"
        cp "$so" "$out"
        stamp "$version" >"$out.meta"
}

case "${1:-}" in
stamp)
        [ $# -eq 2 ] || usage
        stamp "$2"
        ;;
build)
        [ $# -eq 5 ] || usage
        build "$2" "$3" "$4" "$5"
        ;;
*)
        usage
        ;;
esac
