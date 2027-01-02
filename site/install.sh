#!/bin/sh
# Installs the BloodBath command (https://hadeychaker.com/bloodbath) on macOS or Linux:
#
#   curl -fsSL https://hadeychaker.com/bloodbath/install.sh | sh
#
# BLOODBATH_VERSION=v1.2.3  install that release instead of the latest
# BLOODBATH_NO_MODIFY_PATH=1  leave shell profiles alone
#
# It puts `bloodbath` in ~/.local/bin, where BloodBath also puts the programs it
# installs, and adds that folder to PATH if it is not there yet. Every download
# is checked against the checksum published next to it. To remove BloodBath,
# delete ~/.local/bin/bloodbath.

set -eu

REPO=https://github.com/Bigchaka02/Blood-Bath

say() {
	printf '%s\n' "$*"
}

fail() {
	printf 'bloodbath install: %s\n' "$*" >&2
	exit 1
}

https_wget() {
	if wget --help 2>&1 | grep -q -- --https-only; then
		wget --https-only "$@"
	else
		wget "$@"
	fi
}
fetch() {
	if command -v curl >/dev/null 2>&1; then
		curl --proto '=https' --tlsv1.2 -fsSL "$1" -o "$2"
	elif command -v wget >/dev/null 2>&1; then
		https_wget -q "$1" -O "$2"
	else
		fail "needs curl or wget"
	fi
}

latest_tag() {
	if command -v curl >/dev/null 2>&1; then
		url=$(curl --proto '=https' --tlsv1.2 -fsSLI -o /dev/null -w '%{url_effective}' "$REPO/releases/latest")
	else
		url=$(https_wget -q -S --spider "$REPO/releases/latest" 2>&1 | sed -n 's/^ *[Ll]ocation: *//p' | tail -n 1 | tr -d '\r')
	fi
	tag=${url##*/}
	case $tag in
	v[0-9]*) say "$tag" ;;
	*) fail "could not find the latest release at $REPO/releases/latest" ;;
	esac
}

sha256() {
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum "$1" | cut -d ' ' -f 1
	elif command -v shasum >/dev/null 2>&1; then
		shasum -a 256 "$1" | cut -d ' ' -f 1
	else
		fail "needs sha256sum or shasum to check the download"
	fi
}

target() {
	arch=$(uname -m)
	case $(uname -s) in
	Darwin)
		# Under Rosetta uname answers x86_64 on Apple silicon.
		if [ "$(sysctl -n hw.optional.arm64 2>/dev/null || true)" = 1 ]; then
			arch=arm64
		fi
		case $arch in
		arm64 | aarch64) say aarch64-apple-darwin ;;
		*) fail "no download for Macs with an Intel processor" ;;
		esac
		;;
	Linux)
		case $arch in
		x86_64 | amd64) say x86_64-unknown-linux-static ;;
		aarch64 | arm64) say aarch64-unknown-linux-static ;;
		*) fail "no download for $arch Linux" ;;
		esac
		;;
	MINGW* | MSYS* | CYGWIN* | Windows_NT)
		fail "on Windows, download BloodBath from https://hadeychaker.com/bloodbath/get/"
		;;
	*)
		fail "no download for $(uname -s)"
		;;
	esac
}

on_path() {
	case ":$PATH:" in
	*":$1:"*) return 0 ;;
	*) return 1 ;;
	esac
}

main() {
	command -v curl >/dev/null 2>&1 || command -v wget >/dev/null 2>&1 || fail "needs curl or wget"
	if ! command -v tar >/dev/null 2>&1 || ! command -v gzip >/dev/null 2>&1; then
		fail "needs tar and gzip"
	fi
	triple=$(target)
	tag=${BLOODBATH_VERSION:-$(latest_tag)}
	case $tag in
	v*) ;;
	*) tag=v$tag ;;
	esac
	if [ -n "${BLOODBATH_HOME:-}" ]; then
		bin=$BLOODBATH_HOME/bin
	else
		[ -n "${HOME:-}" ] || fail "HOME is not set"
		bin=$HOME/.local/bin
	fi

	name=bloodbath-cli-$tag-$triple
	url=$REPO/releases/download/$tag/$name.tar.gz
	work=$(mktemp -d)
	trap 'rm -rf "$work"' EXIT INT TERM

	say "Downloading BloodBath ${tag#v} for $triple"
	fetch "$url.sha256" "$work/sum" || fail "BloodBath $tag has no command-line download for $triple ($url)"
	fetch "$url" "$work/$name.tar.gz" || fail "could not download $url"
	want=$(cut -d ' ' -f 1 "$work/sum")
	got=$(sha256 "$work/$name.tar.gz")
	[ -n "$want" ] && [ "$want" = "$got" ] || fail "$name.tar.gz does not match its published checksum, so nothing was installed"

	tar -xzf "$work/$name.tar.gz" -C "$work"
	new=$work/$name/bloodbath
	[ -f "$new" ] || fail "$name.tar.gz does not contain bloodbath"
	chmod 755 "$new"
	"$new" --version >/dev/null 2>&1 || fail "the downloaded bloodbath does not run on this computer, so nothing was installed"

	mkdir -p "$bin"
	cp "$new" "$bin/.bloodbath.new-$$"
	mv -f "$bin/.bloodbath.new-$$" "$bin/bloodbath"
	say "Installed $("$bin/bloodbath" --version) to $bin/bloodbath"

	if ! on_path "$bin"; then
		if [ -n "${BLOODBATH_NO_MODIFY_PATH:-}" ]; then
			say "$bin is not on your PATH. Add it, or run: $bin/bloodbath path --add"
		else
			"$bin/bloodbath" path --add
		fi
	fi

	other=$(command -v bloodbath 2>/dev/null || true)
	if [ -n "$other" ] && [ "$other" != "$bin/bloodbath" ] && on_path "$bin"; then
		say "Note: $other comes first on your PATH, so \`bloodbath\` still opens that copy."
	fi

	say ""
	say "Try: bloodbath search jq"
}

main "$@"
