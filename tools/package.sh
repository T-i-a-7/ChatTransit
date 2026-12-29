#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export LC_ALL=C TZ=UTC SOURCE_DATE_EPOCH=1700000000
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export RUSTFLAGS="--remap-path-prefix=$PWD=/src --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
arch=${1:?specify x86_64, aarch64 or src}
version=$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' Cargo.toml)
dest=$PWD/dist
mkdir -p "$dest"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
case "$arch" in
  src)
    name=ctransit-$version-src
    mkdir "$tmp/$name"
    cp --parents .github/workflows/{ci,release}.yml .gitignore AGENTS.md Cargo.toml Cargo.lock \
      docs/assets/banner-original.png src/*.rs tests/*.rs tests/installer.py tools/*.py tools/package.sh tools/sign-release.sh tools/reviewed.json "$tmp/$name/"
    ;;
  x86_64|aarch64)
    target=$arch-unknown-linux-musl
    name=ctransit-$version-linux-$arch
    cargo build --release --locked --target "$target"
    mkdir "$tmp/$name"
    install -m755 "${CARGO_TARGET_DIR:-target}/$target/release/ctransit" "$tmp/$name/"
    python3 tools/licenses.py "$tmp/$name/licenses" "$target"
    ;;
  *) exit 2 ;;
esac
# Keep private exports and local build files out of both archive types.
cp --parents install.sh LICENSE README.md CONTRIBUTING.md docs/{DEPENDENCIES,FORMATS,INSTALLATION,RELEASE,VERIFICATION}.md docs/ROADMAP \
  docs/assets/{banner.webp,terminal.txt} docs/screenshots/{files,review}.svg fixtures/{branches,equal,generic,raw}.json \
  fixtures/{chat,roles}.md fixtures/demo.zip fixtures/sample.jsonl "$tmp/$name/"
python3 tools/check_package.py "$tmp/$name" "$arch"
tar --sort=name --mtime="@$SOURCE_DATE_EPOCH" --owner=0 --group=0 --numeric-owner --mode='u+rwX,go+rX,go-w' -C "$tmp" -cf - "$name" | gzip -n -9 >"$dest/$name.tar.gz"
(cd "$dest"; sha256sum "$name.tar.gz" > "$name.sha256" && sha256sum -c "$name.sha256")
