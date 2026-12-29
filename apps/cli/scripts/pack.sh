#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/../../.."
rm -rf dist && mkdir -p dist/npm dist/cli

bun run --filter './packages/*' build
chmod +x apps/cli/bin/*/*
npm pack ./packages/typescript ./packages/ai-sdk ./apps/cli --ignore-scripts --pack-destination dist/npm
uv build packages/python -o dist/pypi

for name in linux-x64 linux-arm64 darwin-x64 darwin-arm64; do
  tar -czf "dist/cli/stophy-$name.tar.gz" --transform "s/stophy/stophy-$name/" -C "apps/cli/bin/$name" stophy
done
cp apps/cli/bin/win32-x64/stophy.exe dist/cli/stophy-windows-x64.exe
(cd dist/cli && zip -q stophy-windows-x64.exe.zip stophy-windows-x64.exe)

export VERSION ARCH BINARY
VERSION=$(node -p "require('./apps/cli/package.json').version")
for ARCH in amd64 arm64; do
  BINARY="$PWD/apps/cli/bin/linux-${ARCH/amd64/x64}/stophy"
  for format in deb rpm apk archlinux; do
    nfpm package --config <(envsubst < apps/cli/nfpm.yaml) --packager "$format" --target dist/cli/
  done
done
cd dist/cli && sha256sum -- * > checksums.txt
