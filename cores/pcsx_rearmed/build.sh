#!/bin/sh
set -eu

here="$(cd "$(dirname "$0")" && pwd)"

device_cflags="-mcpu=cortex-a53"

usage() {
	echo "usage: $0 stamp COMMIT | build COMMIT TARBALL WORKDIR OUT | host-stamp COMMIT | build-host COMMIT TARBALL WORKDIR OUT" >&2
	exit 2
}

sha256() {
	if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1"; else shasum -a 256 "$1"; fi |
		cut -d' ' -f1
}

patches() {
	for p in "$here"/*.patch; do
		[ -f "$p" ] && echo "$p"
	done
	return 0
}

stamp() {
	echo "commit=$1"
	echo "source=https://github.com/libretro/pcsx_rearmed/archive/$1.tar.gz"
	echo "recipe=make -f Makefile.libretro platform=unix DYNAREC=ari64 BUILTIN_GPU=neon"
	echo "device_cflags=$device_cflags"
	for p in $(patches); do
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

host_platform() {
	if [ "$(uname -s)" = Darwin ]; then echo osx; else echo unix; fi
}

host_stamp() {
	echo "commit=$1"
	echo "source=https://github.com/libretro/pcsx_rearmed/archive/$1.tar.gz"
	echo "recipe=make -f Makefile.libretro platform=$(host_platform)"
	for p in $(patches); do
		echo "patch=$(basename "$p") sha256:$(sha256 "$p")"
	done
}

unpack() {
	commit="$1" tarball="$2" work="$3"
	src="$work/pcsx_rearmed-$commit"

	rm -rf "$work"
	mkdir -p "$work"
	tar -xzf "$tarball" -C "$work"
	if [ ! -f "$src/Makefile.libretro" ]; then
		echo "$tarball does not hold pcsx_rearmed-$commit/Makefile.libretro" >&2
		exit 1
	fi
	for p in $(patches); do
		patch -p1 --batch --forward -d "$src" <"$p"
	done
}

build() {
	commit="$1" tarball="$2" work="$3" out="$4"
	unpack "$commit" "$tarball" "$work"
	src="$work/pcsx_rearmed-$commit"

	CFLAGS="$device_cflags" CXXFLAGS="$device_cflags" make -C "$src" -f Makefile.libretro \
		platform=unix DYNAREC=ari64 BUILTIN_GPU=neon \
		GIT_VERSION=" $(printf %s "$commit" | cut -c1-7)" \
		-j"$(getconf _NPROCESSORS_ONLN)"

	mkdir -p "$(dirname "$out")"
	cp "$src/pcsx_rearmed_libretro.so" "$out"
	stamp "$commit" >"$out.meta"
}

build_host() {
	commit="$1" tarball="$2" work="$3" out="$4"
	unpack "$commit" "$tarball" "$work"
	src="$work/pcsx_rearmed-$commit"
	platform="$(host_platform)"

	make -C "$src" -f Makefile.libretro platform="$platform" \
		GIT_VERSION=" $(printf %s "$commit" | cut -c1-7)" \
		-j"$(getconf _NPROCESSORS_ONLN)"

	mkdir -p "$(dirname "$out")"
	cp "$src/pcsx_rearmed_libretro.${out##*.}" "$out"
	host_stamp "$commit" >"$out.meta"
}

case "${1:-}" in
stamp)
	[ $# -eq 2 ] && [ -n "$2" ] || usage
	stamp "$2"
	;;
host-stamp)
	[ $# -eq 2 ] && [ -n "$2" ] || usage
	host_stamp "$2"
	;;
build)
	[ $# -eq 5 ] && [ -n "$2" ] && [ -n "$3" ] && [ -n "$4" ] && [ -n "$5" ] || usage
	build "$2" "$3" "$4" "$5"
	;;
build-host)
	[ $# -eq 5 ] && [ -n "$2" ] && [ -n "$3" ] && [ -n "$4" ] && [ -n "$5" ] || usage
	build_host "$2" "$3" "$4" "$5"
	;;
*)
	usage
	;;
esac
