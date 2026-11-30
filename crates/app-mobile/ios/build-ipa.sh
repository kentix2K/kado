#!/usr/bin/env bash
# Construit kado.ipa (NON signé) pour iPhone, sur macOS (GitHub Actions). Sideloadly signe
# ensuite l'IPA et l'installe. Même méthode qu'Onde et Carnet.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
IOS="$ROOT/crates/app-mobile/ios"
OUT="$ROOT/target/ios"
APP="$OUT/stage/Payload/Kado.app"
export IPHONEOS_DEPLOYMENT_TARGET=17.0
cd "$ROOT"
cargo test --locked -p kado-core
cargo build --release --locked --target aarch64-apple-ios -p kado-mobile
rm -rf "$OUT"
mkdir -p "$APP"
cp target/aarch64-apple-ios/release/kado-mobile "$APP/kado"
cp "$IOS/Info.plist" "$IOS/AppIcon60x60@2x.png" "$IOS/AppIcon60x60@3x.png" "$APP/"
printf 'APPL????' > "$APP/PkgInfo"
plutil -lint "$APP/Info.plist"
(cd "$OUT/stage" && zip -qry "$OUT/kado.ipa" Payload)
rm -rf "$OUT/stage"
stat -f '%z octets' "$OUT/kado.ipa" | tee "$OUT/sizes.txt"
