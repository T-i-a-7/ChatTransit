#!/bin/sh
# Sign exactly the three archives for the current Cargo version.
set -eu
draft=
if [ "${1-}" = --draft ]; then
    draft=1
    shift
fi
case $# in
    0) key=${HOME:?Set HOME or provide an absolute key path.}/.config/chattransit/keys/release-private.pem ;;
    1) key=$1 ;;
    *) echo 'Usage: sh tools/sign-release.sh [--draft] [/absolute/path/to/private.pem]' >&2; exit 1 ;;
esac
[ -f "$key" ] && [ -r "$key" ] || { echo "Cannot read signing key: $key" >&2; exit 1; }
case $key in /*) ;; *) echo 'Use an absolute key path.' >&2; exit 1 ;; esac
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' Cargo.toml)
prefix=ctransit-$version
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sed -n '/^-----BEGIN PUBLIC KEY-----$/,/^-----END PUBLIC KEY-----$/p' install.sh > "$tmp/pub"
openssl pkey -pubin -in "$tmp/pub" -noout ||
    { echo 'Pin the public key in install.sh before signing.' >&2; exit 1; }
cd dist
set -- "$prefix-linux-x86_64.tar.gz" "$prefix-linux-aarch64.tar.gz" "$prefix-src.tar.gz"
sha256sum "$@" > "$tmp/SHA256SUMS"
if [ -n "$draft" ]; then
    cmp SHA256SUMS "$tmp/SHA256SUMS" ||
        { echo 'Draft checksums do not match the three archives.' >&2; exit 1; }
else
    for asset do
        sha256sum "$asset" > "$tmp/expected"
        cmp "${asset%.tar.gz}.sha256" "$tmp/expected"
    done
fi
openssl dgst -sha256 -sign "$key" -out "$tmp/SHA256SUMS.sig" "$tmp/SHA256SUMS"
openssl dgst -sha256 -verify "$tmp/pub" -signature "$tmp/SHA256SUMS.sig" "$tmp/SHA256SUMS"
mv "$tmp/SHA256SUMS" "$tmp/SHA256SUMS.sig" .
