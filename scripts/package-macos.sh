#!/usr/bin/env bash
set -euo pipefail
# 两个架构共用一个运行器。原始更新包同名，必须按架构分开保存。
mkdir -p mac-installers
for arch in aarch64 x86_64; do
  target="$arch-apple-darwin"
  pnpm tauri build --config src-tauri/tauri.release.conf.json --target "$target" --bundles app,dmg -- --locked
  bundle="src-tauri/target/$target/release/bundle"
  app="$bundle/macos/Pony Mail.app"
  cpu=arm64; label=aarch64
  if [[ "$arch" == x86_64 ]]; then cpu=x86_64; label=x64; fi
  test "$(lipo -archs "$app/Contents/MacOS/ponymail-desktop")" = "$cpu"
  codesign --verify --deep --strict --verbose=2 "$app"
  xcrun stapler validate "$app"
  spctl --assess --type execute --verbose=2 "$app"
  cp "$bundle"/dmg/*.dmg "mac-installers/pony_$label.dmg"
  cp "$app.tar.gz" "mac-installers/pony_$label.app.tar.gz"
  cp "$app.tar.gz.sig" "mac-installers/pony_$label.app.tar.gz.sig"
done
