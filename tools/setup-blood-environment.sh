#!/bin/bash
# Linux only. Install in a dedicated directory without replacing system tools.
set -euo pipefail

version=0.0.30
root=${BLOOD_INSTALL_DIR:-"$HOME/.local/share/codecallnavigator/blood-$version"}
case "$(uname -sm)" in
    "Linux aarch64")
        arch=arm64
        backlog_arch=arm64
        sdk_sha=db755c912a1de54152ba1cb7bebcc0cf7266356416df4f29e650df3bae96a387
        backlog_sha=8b8928bf0dcbc83f82cbd2c77668799fe9b3463511acdf62fe3f02fb0a486aa9
        ;;
    "Linux x86_64")
        arch=x86_64
        backlog_arch=x64
        sdk_sha=634709a5df3dcea0b6922ad6d48c426cfe92987f1457c4a13e678ab4915cf1ab
        backlog_sha=c20d5c51aa95b66d5c89428927bb0a16dc7beb9110683d66387e0514925f274a
        ;;
    *) echo "Requires Linux arm64 or x86_64" >&2; exit 1 ;;
esac

if [[ "$arch" == arm64 ]]; then
    cc=${BLOOD_CC:-clang}
    banner=$("$cc" --version)
    if [[ ! "$banner" =~ clang[[:space:]]version[[:space:]]([0-9]+)\. ]] || (( BASH_REMATCH[1] < 18 )); then
        echo "Blood on Linux arm64 requires Clang 18+. Set BLOOD_CC to a compatible compiler." >&2
        exit 1
    fi
fi

download_verified() {
    curl --proto '=https' --proto-redir '=https' --retry 3 --connect-timeout 30 \
        --max-time 600 -fsSL "$1" -o "$2"
    printf '%s  %s\n' "$3" "$2" | sha256sum --check -
}

if [[ ! -e "$root" ]]; then
    mkdir -p "$(dirname "$root")"
    stage=$(mktemp -d "$root.tmp.XXXXXXXX")
    trap 'rm -rf -- "$stage"' EXIT
    sdk="https://github.com/anomalyco/blood/releases/download/v$version/blood-$version-linux-$arch.tar.gz"
    download_verified "$sdk" "$stage/sdk.tar.gz" "$sdk_sha"
    mkdir "$stage/install"
    tar -xzf "$stage/sdk.tar.gz" --no-same-owner -C "$stage/install"
    download_verified "https://github.com/MrLesk/Backlog.md/releases/download/v1.55.3/backlog-bun-linux-$backlog_arch" \
        "$stage/install/backlog" "$backlog_sha"
    chmod 755 "$stage/install/backlog"
    test -s "$stage/install/std-store/sysroot.k2"
    mv -T "$stage/install" "$root"
fi
BLOOD_TOOLCHAIN=local "$root/blood" --version | grep -F "blood $version " | grep -F 'store vintage #0a10e4f8)'
"$root/backlog" --version | grep -F '1.55.3'
printf 'export PATH=%q:$PATH\n' "$root"
