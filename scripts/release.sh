#!/usr/bin/env bash
PRETTY_TEST="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/pretty_cargo_test.py"
set -euo pipefail

ALLOW_DIRTY=0
SKIP_CHECKS=0
DRY_RUN=0
SIGN=0
VERIFY_TAG=""

while [ "$#" -gt 0 ]; do
    case "$1" in
        --allow-dirty) ALLOW_DIRTY=1 ;;
        --skip-checks) SKIP_CHECKS=1 ;;
        --dry-run) DRY_RUN=1 ;;
        --sign) SIGN=1 ;;
        --verify-tag)
            shift
            VERIFY_TAG="${1:?--verify-tag erwartet einen Tag-Namen, z. B. v0.2.5}"
            ;;
        -h|--help)
            cat << 'USAGE'
Nutzung: ./scripts/release.sh [OPTIONEN]
  --verify-tag <tag>  Prüft hart, dass <tag> exakt v<Cargo.toml-version> entspricht
  --sign              Signiert SHA256SUMS.txt (via CODECRAFT_SIGN_CMD oder gpg)
  --skip-checks       Überspringt clippy/test/--self-test
  --allow-dirty       Erlaubt uncommittete Änderungen
  --dry-run           Führt nur Versions-/Tag-Guards aus und zeigt den Plan
USAGE
            exit 0
            ;;
        *)
            echo "Unbekannte Option: $1" >&2
            exit 2
            ;;
    esac
    shift
done

read_cargo_version() {
    python3 -c 'import re; t=open("Cargo.toml",encoding="utf-8").read(); m=re.search(r"(?ms)^\[package\].*?^version\s*=\s*\"([^\"]+)\"", t); print(m.group(1) if m else "")'
}

CARGO_VER="$(read_cargo_version)"
if [ -z "$CARGO_VER" ]; then
    echo "FEHLER: Konnte [package].version aus Cargo.toml nicht lesen." >&2
    exit 1
fi
EXPECTED_TAG="v${CARGO_VER}"
OUT_DIR="dist/${EXPECTED_TAG}"

echo "[1/5] Versions- & Git-Guard (Cargo.toml = ${CARGO_VER}, erwarteter Tag = ${EXPECTED_TAG})"

if [ -n "$VERIFY_TAG" ] && [ "$VERIFY_TAG" != "$EXPECTED_TAG" ]; then
    echo "FEHLER: --verify-tag '${VERIFY_TAG}' passt nicht zu Cargo.toml (${EXPECTED_TAG})." >&2
    exit 1
fi

if HEAD_TAG="$(git describe --tags --exact-match HEAD 2>/dev/null)"; then
    if [ "$HEAD_TAG" != "$EXPECTED_TAG" ]; then
        echo "FEHLER: HEAD trägt Tag '${HEAD_TAG}', erwartet wird '${EXPECTED_TAG}'." >&2
        exit 1
    fi
    echo "  OK: HEAD-Tag '${HEAD_TAG}' stimmt exakt überein."
fi

if [ "$ALLOW_DIRTY" = "0" ] && [ -n "$(git status --porcelain)" ]; then
    echo "FEHLER: Arbeitsverzeichnis ist nicht sauber (nutze --allow-dirty für Trockentest)." >&2
    exit 1
fi

if [ "$DRY_RUN" = "1" ]; then
    echo "[dry-run] Zielverzeichnis: ${OUT_DIR}"
    echo "[dry-run] Artefakte: codecraft-linux-x86_64.tar.gz, codecraft_${CARGO_VER}_amd64.deb, SHA256SUMS.txt"
    echo "[dry-run] Checks: $([ "$SKIP_CHECKS" = "1" ] && echo "übersprungen" || echo "clippy, check --no-default-features, test, --self-test")"
    echo "[dry-run] Signierung: $([ "$SIGN" = "1" ] || [ -n "${CODECRAFT_SIGN_CMD:-}" ] && echo "aktiv" || echo "aus")"
    exit 0
fi

if [ "$SKIP_CHECKS" = "0" ]; then
    echo "[2/5] Qualitäts-Checks (clippy, --no-default-features, unit tests, --self-test)..."
    cargo clippy --all-targets -- -D warnings
    cargo check --no-default-features
    "$PRETTY_TEST" --features maintainer-qa --bin codecraft
    cargo run --features maintainer-qa -- --self-test
else
    echo "[2/5] Qualitäts-Checks übersprungen (--skip-checks)."
fi

echo "[3/5] Release-Build (--no-default-features)..."
cargo build --release --no-default-features
test -x target/release/codecraft

echo "[4/5] Paketierung nach ${OUT_DIR}..."
rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"
tar -czf "${OUT_DIR}/codecraft-linux-x86_64.tar.gz" -C target/release codecraft

if command -v dpkg-deb >/dev/null 2>&1; then
    PKG_DIR="$(mktemp -d)"
    trap 'rm -rf "$PKG_DIR"' EXIT
    mkdir -p "$PKG_DIR/DEBIAN" "$PKG_DIR/usr/bin" "$PKG_DIR/usr/share/applications" "$PKG_DIR/usr/share/pixmaps"
    cp target/release/codecraft "$PKG_DIR/usr/bin/codecraft"
    chmod 755 "$PKG_DIR/usr/bin/codecraft"
    if [ -f assets/icon.png ]; then
        cp assets/icon.png "$PKG_DIR/usr/share/pixmaps/codecraft.png"
    fi
    cat > "$PKG_DIR/DEBIAN/control" << EOF
Package: codecraft
Version: ${CARGO_VER}
Section: devel
Priority: optional
Architecture: amd64
Maintainer: CodeCraft Maintainers <noreply@github.com>
Depends: libc6, libgtk-3-0, libxkbcommon0
Recommends: git, ripgrep
Description: Native local-first Rust/egui IDE (public read-only self-test build)
EOF
    cat > "$PKG_DIR/usr/share/applications/codecraft.desktop" << 'EOF'
[Desktop Entry]
Name=CodeCraft
Comment=Local-first Rust/egui IDE
Exec=/usr/bin/codecraft
Icon=codecraft
Terminal=false
Type=Application
Categories=Development;IDE;
EOF
    dpkg-deb --root-owner-group --build "$PKG_DIR" "${OUT_DIR}/codecraft_${CARGO_VER}_amd64.deb"
else
    echo "  HINWEIS: dpkg-deb nicht gefunden, .deb wird übersprungen."
fi

echo "[5/5] SHA256SUMS.txt erstellen & prüfen..."
(
    cd "$OUT_DIR"
    mapfile -t FILES < <(find . -maxdepth 1 -type f ! -name 'SHA256SUMS.txt*' -printf '%f\n' | LC_ALL=C sort)
    sha256sum "${FILES[@]}" > SHA256SUMS.txt
    sha256sum -c SHA256SUMS.txt
)

if [ "$SIGN" = "1" ] || [ -n "${CODECRAFT_SIGN_CMD:-}" ]; then
    if [ -n "${CODECRAFT_SIGN_CMD:-}" ]; then
        echo "[sign] Signiere mit CODECRAFT_SIGN_CMD..."
        sh -c "$CODECRAFT_SIGN_CMD \"\$1\"" _ "${OUT_DIR}/SHA256SUMS.txt"
    elif command -v gpg >/dev/null 2>&1; then
        echo "[sign] Signiere SHA256SUMS.txt mit gpg..."
        gpg --batch --yes --detach-sign --armor -o "${OUT_DIR}/SHA256SUMS.txt.asc" "${OUT_DIR}/SHA256SUMS.txt"
    else
        echo "FEHLER: --sign gesetzt, aber weder CODECRAFT_SIGN_CMD noch gpg verfügbar." >&2
        exit 1
    fi
fi

echo "FERTIG: Artefakte liegen in ${OUT_DIR}"
echo "Nächste Schritte (falls Tag noch nicht gepusht):"
echo "  git tag -a ${EXPECTED_TAG} -m \"Release ${EXPECTED_TAG}\""
echo "  git push origin main && git push origin ${EXPECTED_TAG}"
