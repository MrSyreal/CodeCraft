#!/usr/bin/env bash
PRETTY_TEST="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/pretty_cargo_test.py"
set -euo pipefail

TARGET_DIR="${1:?Usage: $0 <staged-or-public-dir>}"
[[ -d "${TARGET_DIR}/src" ]] || { echo "FEHLER: src fehlt in $TARGET_DIR" >&2; exit 2; }

for forbidden in \
  "src/sync" \
  "src/sync.rs" \
  "src/self_test/optimize.rs" \
  "src/self_test/prompt.rs" \
  "src/self_test/scanner.rs" \
  "src/self_test/ui/qa_picker.rs" \
  "src/self_test/ui/ai_tab.rs" \
  "src/ui/dialogs/sync_hub.rs" \
  "scripts/sync_public.sh"; do
  if [[ -e "${TARGET_DIR}/${forbidden}" ]]; then
    echo "FAIL: Privates Modul darf im Export nicht vorhanden sein: ${forbidden}" >&2
    exit 1
  fi
done

if grep -rnE 'CodeCraft-Private|github-private|BEGIN PUBLIC-STRIP|END PUBLIC-STRIP' "${TARGET_DIR}/src" "${TARGET_DIR}/README.md" 2>/dev/null; then
  echo "FAIL: Private Repo-/Strip-Referenzen im Export gefunden." >&2
  exit 1
fi

if grep -nE 'maintainer-qa[[:space:]]*=[[:space:]]*\[[^]]*\]' "${TARGET_DIR}/Cargo.toml" 2>/dev/null | grep -vq 'maintainer-qa[[:space:]]*=[[:space:]]*\[\]'; then
  echo "FAIL: Nicht-leere maintainer-qa-Abhängigkeit in Cargo.toml gefunden." >&2
  exit 1
fi

(
  cd "$TARGET_DIR"
  cargo check --no-default-features --locked 2>/dev/null || cargo check --no-default-features
  "$PRETTY_TEST" --no-default-features
)

echo "PASS: Public-Gate grün für $TARGET_DIR"
