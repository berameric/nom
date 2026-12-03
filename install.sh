#!/bin/sh
set -eu

REPO="berameric/nom"
INSTALL_DIR="${HOME}/.nom/bin"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Darwin) OS_KEY="darwin" ;;
  Linux)  OS_KEY="linux" ;;
  *)
    echo "error: unsupported OS: $OS" >&2
    exit 1
    ;;
esac

case "$ARCH" in
  arm64|aarch64) ARCH_KEY="arm64" ;;
  x86_64|amd64)  ARCH_KEY="x86_64" ;;
  *)
    echo "error: unsupported architecture: $ARCH" >&2
    exit 1
    ;;
esac

TARGET="${OS_KEY}-${ARCH_KEY}"
ASSET="nom-${TARGET}.tar.gz"
URL="https://github.com/${REPO}/releases/latest/download/${ASSET}"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Installing nom for ${TARGET}..."
curl -fsSL "$URL" -o "${TMP_DIR}/${ASSET}"

mkdir -p "$INSTALL_DIR"
tar -xzf "${TMP_DIR}/${ASSET}" -C "$TMP_DIR"
install -m 0755 "${TMP_DIR}/nom" "${INSTALL_DIR}/nom"

if [ "$OS_KEY" = "darwin" ]; then
  xattr -d com.apple.quarantine "${INSTALL_DIR}/nom" 2>/dev/null || true
fi

"${INSTALL_DIR}/nom" init-path
echo "Done! Restart your terminal (or run \`source ~/.bashrc\` / \`source ~/.zshrc\`), then run \`nom login\`."
