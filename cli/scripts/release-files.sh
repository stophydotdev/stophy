#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
out="$(dirname "$PWD")/target/release-files"
mkdir -p "$out"
export VERSION
VERSION=$(node -p "require('./package.json').version")

for platform in linux-x64 linux-arm64 darwin-x64 darwin-arm64; do
  cp "bin/$platform/stophy" "$out/stophy-$platform"
  tar -czf "$out/stophy-$platform.tar.gz" -C "$out" "stophy-$platform"
done
cp bin/win32-x64/stophy.exe "$out/stophy-windows-x64.exe"
(cd "$out" && zip -q stophy-windows-x64.exe.zip stophy-windows-x64.exe)

for ARCH in amd64 arm64; do
  export ARCH BINARY="$out/stophy-linux-${ARCH/amd64/x64}"
  config=$(envsubst < nfpm.yaml)
  for format in deb rpm apk archlinux; do
    nfpm package --config <(printf '%s\n' "$config") --packager "$format" --target "$out/"
  done
done

cd "$out"
rm stophy-linux-x64 stophy-linux-arm64 stophy-darwin-x64 stophy-darwin-arm64
sha256sum -- * > checksums.txt
