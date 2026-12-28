#!/usr/bin/env bash
PRETTY_TEST="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/pretty_cargo_test.py"
set -euo pipefail

TARGET_DIR="${1:-$HOME/codecraft-public}"

echo "[1/4] Qualitäts- & Public-Export-Gate prüfen..."
cargo clippy --no-default-features --all-targets -- -D warnings
"$PRETTY_TEST" --no-default-features
cargo run --no-default-features --quiet -- --self-test

if [ ! -d "$TARGET_DIR" ]; then
    echo "Fehler: Zielverzeichnis '$TARGET_DIR' existiert nicht."
    echo "Nutzung: ./scripts/sync_public.sh /pfad/zu/codecraft-public"
    exit 1
fi

echo "[2/4] Synchronisiere öffentlichen Code nach $TARGET_DIR (ohne KI-Optimierer & ohne Sync-Hub) ..."
rsync -av --delete \
    --exclude '.git/' \
    --exclude 'target/' \
    --exclude 'src/self_test/optimize.rs' \
    --exclude 'src/self_test/prompt.rs' \
    --exclude 'src/self_test/scanner.rs' \
    --exclude 'src/self_test/ui/qa_picker.rs' \
    --exclude 'src/self_test/ui/ai_tab.rs' \
    --exclude 'src/sync/' \
    --exclude 'src/ui/dialogs/sync_hub.rs' \
    --exclude 'scripts/sync_public.sh' \
    --exclude '*.bak' \
    ./ "$TARGET_DIR/"

# Altlasten entfernen, die durch --exclude von rsync --delete unberührt bleiben
rm -rf "$TARGET_DIR/src/sync.rs" "$TARGET_DIR/src/sync" "$TARGET_DIR/src/ui/dialogs/sync_hub.rs" "$TARGET_DIR/src/self_test/ui/ai_tab.rs"

# Public-Cargo.toml auf default = [] umstellen (Read-Only Self-Test aktiv, maintainer-qa aus)
sed -i 's/^default = \["maintainer-qa"\]/default = []/' "$TARGET_DIR/Cargo.toml"
sed -i 's/^maintainer-qa[[:space:]]*=.*/maintainer-qa = []/' "$TARGET_DIR/Cargo.toml"

echo "[3/4] Prüfe Public-Build & Read-Only Self-Test im Zielverzeichnis..."
(
    cd "$TARGET_DIR"
    cargo clippy --no-default-features --all-targets -- -D warnings
    "$PRETTY_TEST" --no-default-features
    cargo run --no-default-features --quiet -- --self-test
)

echo "[4/4] Fertig! Im Zielverzeichnis '$TARGET_DIR' jetzt 'git status' prüfen und committen/pushen."
