#!/bin/sh
# ChatTransit per-user Linux installer. Keep execution last for curl | sh.
set -eu
export LC_ALL=C
unset TAR_OPTIONS
umask 077
releases=https://github.com/T-i-a-7/ChatTransit/releases

release_key() {
    cat <<'PUBLIC_KEY'
-----BEGIN PUBLIC KEY-----
MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEIr48BIAkp8i7bFNOtKKuLyhuik2Y
FBx4ZQy5OSoWLLdFvfostRrKL/MquV84VfGk+g2+FUIxfgYX5QpqJTTGbg==
-----END PUBLIC KEY-----
PUBLIC_KEY
}

# Only decorate terminal output. A piped installation has no interactive stdin.
accent= highlight= success= failure= reset=
tick='OK'
rail='|'
cap='+'
brand='ChatTransit'
if [ -t 1 ] && [ "${TERM:-dumb}" != dumb ]; then
    tick='✓'
    rail='│'
    cap='╰'
    brand='⇢ ChatTransit'
fi
if [ -t 1 ] && [ "${TERM:-dumb}" != dumb ] && [ -z "${NO_COLOR+x}" ]; then
    accent=$(printf '\033[1;38;5;215m')
    highlight=$(printf '\033[1;38;5;147m')
    success=$(printf '\033[38;5;121m')
    failure=$(printf '\033[1;38;5;210m')
    reset=$(printf '\033[0m')
fi

die() {
    if [ -t 2 ]; then
        printf '\n  %s! ChatTransit%s  %s\n' "$failure" "$reset" "$*" >&2
    else
        printf 'ChatTransit: %s\n' "$*" >&2
    fi
    exit 1
}

step() {
    printf '  %s%s%s  %s\n' "$highlight" "$1" "$reset" "$2"
}

done_step() {
    printf '   %s%s%s   %s%s%s %s\n' "$highlight" "$rail" "$reset" "$success" "$tick" "$reset" "$1"
}

fetch() {
    curl -q --fail --silent --show-error --location --proto '=https' \
        --proto-redir '=https' --connect-timeout 15 --max-time 180 \
        --retry 2 --output "$2" "$1" || die "Download failed. Check your connection and the latest signed release."
}

digest() {
    sum=$(sha256sum < "$1") || die "Cannot read $1."
    printf '%s\n' "${sum%% *}"
}

# Only manage our own symlink and the exact binary recorded in its target.
# Even an unrecognized package manager or a manually copied binary is safe.
check_owner() {
    file=$1
    for manager in dpkg-query rpm pacman apk; do
        command -v "$manager" >/dev/null 2>&1 || continue
        case $manager in
            dpkg-query) set -- -S ;;
            rpm) set -- -qf ;;
            pacman) set -- -Qo ;;
            apk) set -- info --who-owns ;;
        esac
        if "$manager" "$@" "$file" >/dev/null 2>&1; then
            die "$file belongs to $manager. Use your package manager."
        fi
    done
}

inspect() {
    found=$(command -v ctransit || :)
    if [ -n "$found" ] && [ "$found" != "$bin" ]; then
        die "Found another ctransit at $found. Use its original installer or package manager."
    fi
    old=
    if [ -L "$bin" ]; then
        old=$(readlink "$bin") || die "Cannot inspect $bin."
        dir=${old%/*}
        [ "${dir%/*}" = "$base" ] && [ "$old" = "$dir/ctransit" ] &&
            [ ! -L "$dir" ] && [ -f "$old" ] && [ ! -L "$old" ] ||
            die "Unrecognized installation at $bin. Leaving it unchanged."
        stamp=${dir##*/}
        printf '%s\n' "$stamp" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+-[a-f0-9]{64}$' &&
            [ "$stamp" = "${stamp%-*}-$(digest "$old")" ] ||
            die "Installed file changed. Leaving it unchanged."
        installed=${stamp%-*}
        check_owner "$old"
    elif [ -e "$bin" ]; then
        die "$bin already exists. Only installations made by this script can be managed."
    fi
    check_owner "$bin"
}

report_path() {
    printf '\n  %sNext steps%s\n' "$accent" "$reset"
    case ":${PATH-}:" in
        *":$bindir:"*) ;;
        *) printf '%s\n' '    Add the directory to your PATH for this shell' '    export PATH="$HOME/.local/bin:$PATH"' ;;
    esac
    printf '    %s%-17s%s %s\n' "$highlight" 'ctransit' "$reset" 'Open the converter' \
        "$highlight" 'ctransit --help' "$reset" 'See commands and examples'
    printf '\n'
}

remove_old() {
    rm -f "$old"
    rmdir "$dir" 2>/dev/null || :
}

install_latest() {
    step "1/3" "Check the latest signed release"
    release_key > "$work/public.pem"
    openssl pkey -pubin -in "$work/public.pem" -noout 2>/dev/null ||
        die "Invalid release public key. Check your copy of install.sh."
    fetch "$releases/latest/download/SHA256SUMS" "$work/sums"
    fetch "$releases/latest/download/SHA256SUMS.sig" "$work/sig"
    openssl dgst -sha256 -verify "$work/public.pem" -signature "$work/sig" "$work/sums" >/dev/null ||
        die "Release signature verification failed."

    entry=$(awk -v arch="$arch" '
        NF == 2 && $2 ~ ("^ctransit-[0-9]+[.][0-9]+[.][0-9]+-linux-" arch "[.]tar[.]gz$") {
            count++; print $1 " " $2
        }
        END {if (count != 1) exit 1}
    ' "$work/sums") || die "Expected exactly one Linux archive for $arch."
    expected=${entry%% *}
    name=${entry#* }
    package=${name%.tar.gz}
    version=${package#ctransit-}
    version=${version%-linux-*}
    done_step "Signature verified for v$version"
    if [ -n "$old" ]; then
        if [ "$installed" = "v$version" ]; then
            printf '\n  %sAlready up to date.%s  ChatTransit %s\n' "$success" "$reset" "$version"
            report_path
            return
        fi
        newest=$(printf '%s\n' "${installed#v}" "$version" | sort -V | tail -n 1)
        [ "$newest" = "$version" ] || die "Refusing to downgrade $installed."
    fi

    step "2/3" "Download the Linux $arch archive"
    fetch "$releases/download/v$version/$name" "$work/archive"
    [ "$(digest "$work/archive")" = "$expected" ] || die "Archive checksum mismatch."
    done_step "SHA-256 checksum verified"
    step "3/3" "Check the executable and install ctransit"
    # Stream only the expected member. Never extract paths from the archive.
    tar -xzOf "$work/archive" "$package/ctransit" > "$work/ctransit" ||
        die "Missing or unreadable executable."
    chmod 755 "$work/ctransit"
    actual=$("$work/ctransit" --version) && [ "$actual" = "ChatTransit $version" ] ||
        die "Executable failed the version check."
    target="$base/v$version-$(digest "$work/ctransit")"
    mkdir "$target" || die "Cannot create $target. No files replaced."
    staged=$target
    mv "$work/ctransit" "$target/ctransit"
    if [ -n "$old" ]; then
        ln -s "$target/ctransit" "$work/new"
        [ "$(readlink "$bin")" = "$old" ] || die "Installation changed during update."
        mv -Tf "$work/new" "$bin"
    else
        ln -sT "$target/ctransit" "$bin" || die "Cannot create $bin. No files replaced."
    fi
    staged=
    if [ -n "$old" ]; then remove_old; fi
    done_step "Executable verified and installed"
    printf '   %s%s%s   %sReady%s  ChatTransit %s\n' "$highlight" "$cap" "$reset" "$success" "$reset" "$version"
    report_path
}

cleanup() {
    if [ -n "$staged" ] && [ "$(readlink "$bin" || :)" != "$staged/ctransit" ]; then
        rm -f "$staged/ctransit"
        rmdir "$staged" 2>/dev/null || :
    fi
    if [ -n "$work" ]; then rm -rf "$work"; fi
    rmdir "$lock"
    rmdir "$base" 2>/dev/null || :
}

main() {
    [ "$#" -le 1 ] || die "Usage: sh install.sh [--update | --uninstall]"
    action=${1-install}
    case "$action" in
        install|--update|--uninstall) ;;
        --help|-h)
            printf '%s\n' 'ChatTransit for Linux' \
                '  sh install.sh              Install ctransit for your account' \
                '  sh install.sh --update     Check and install the latest signed release' \
                '  sh install.sh --uninstall  Remove ctransit and keep your conversations'
            return ;;
        *) die "Usage: sh install.sh [--update | --uninstall]" ;;
    esac
    [ "$(uname -s)" = Linux ] || die "Only Linux is supported."
    case "$(uname -m)" in
        x86_64|amd64) arch=x86_64 ;;
        aarch64|arm64) arch=aarch64 ;;
        *) die "Expected x86_64 or ARM64." ;;
    esac
    case ${HOME-} in /*) ;; *) die "Expected an absolute HOME path." ;; esac
    bindir=$HOME/.local/bin
    bin=$bindir/ctransit
    base=$HOME/.local/share/chattransit-installer
    [ ! -L "$base" ] || die "Refusing a symbolic link at $base."
    case $action in
        install) label=Install ;;
        --update) label=Update ;;
        --uninstall) label=Uninstall ;;
    esac
    printf '\n  %s%s%s   /   %s%s%s\n' "$accent" "$brand" "$reset" "$highlight" "$label" "$reset"
    printf '  Linux %s  %s  %s\n\n' "$arch" "$rail" "$bin"
    mkdir -p "$base"
    lock=$base/.lock
    mkdir "$lock" 2>/dev/null || die "Installer locked at $lock."
    work=
    staged=
    trap cleanup EXIT
    trap 'exit 1' HUP INT TERM
    inspect
    if [ -n "$old" ]; then
        printf '  Current    %s\n\n' "$installed"
    fi
    case "$action" in
        --uninstall)
            [ -n "$old" ] || die "No script-managed installation found."
            step "1/1" "Remove $installed and its command link"
            rm "$bin"
            remove_old
            done_step "ChatTransit removed. Conversation files were preserved."
            return ;;
        --update) [ -n "$old" ] || die "Run sh install.sh first." ;;
        install)
            if [ -n "$old" ]; then
                printf '  Already installed (%s). Use sh install.sh --update.\n' "$installed"
                report_path
                return
            fi ;;
    esac
    for cmd in curl openssl tar gzip sha256sum awk mktemp; do
        command -v "$cmd" >/dev/null 2>&1 || die "Missing command: $cmd"
    done
    mkdir -p "$bindir"
    work=$(mktemp -d "$base/.work.XXXXXXXX")
    install_latest
}

main "$@"
