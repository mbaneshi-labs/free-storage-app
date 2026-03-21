#!/usr/bin/env bash
set -euo pipefail

INSTALL_DIR="$HOME/.local/bin"
BINARY_NAME="fs"

echo "=== fs tool installer ==="
echo ""

# --- Check Rust toolchain ---
if command -v cargo &>/dev/null; then
    echo "[ok] Rust toolchain found: $(rustc --version)"
else
    echo "[error] Rust toolchain not found."
    echo "  Install via: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

# --- Check Node.js (optional, for web UI) ---
if command -v node &>/dev/null; then
    echo "[ok] Node.js found: $(node --version) (web UI will be available)"
    HAS_NODE=1
else
    echo "[skip] Node.js not found. Web UI will not be built."
    echo "  Install via: https://nodejs.org or 'brew install node'"
    HAS_NODE=0
fi

echo ""

# --- Build frontend (optional) ---
if [ "$HAS_NODE" -eq 1 ]; then
    echo "Building frontend..."
    (cd frontend && npm install && npm run build) || echo "[warn] Frontend build failed; continuing without web UI."
    echo ""
fi

# --- Build release binary ---
echo "Building release binary..."
cargo build --release -p fs-tool
echo "[ok] Build complete."
echo ""

# --- Install binary ---
mkdir -p "$INSTALL_DIR"
cp target/release/"$BINARY_NAME" "$INSTALL_DIR/$BINARY_NAME"
echo "[ok] Installed $BINARY_NAME to $INSTALL_DIR/$BINARY_NAME"

# --- Update PATH if needed ---
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    SHELL_RC=""
    if [ -n "${ZSH_VERSION:-}" ] || [ "$(basename "$SHELL")" = "zsh" ]; then
        SHELL_RC="$HOME/.zshrc"
    elif [ -n "${BASH_VERSION:-}" ] || [ "$(basename "$SHELL")" = "bash" ]; then
        SHELL_RC="$HOME/.bashrc"
    fi

    if [ -n "$SHELL_RC" ] && [ -f "$SHELL_RC" ]; then
        if ! grep -q 'export PATH="\$HOME/.local/bin:\$PATH"' "$SHELL_RC" 2>/dev/null; then
            echo '' >> "$SHELL_RC"
            echo '# Added by fs installer' >> "$SHELL_RC"
            echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$SHELL_RC"
            echo "[ok] Added ~/.local/bin to PATH in $SHELL_RC"
        fi
    fi
    export PATH="$INSTALL_DIR:$PATH"
fi

# --- Shell completions (optional) ---
echo ""
read -rp "Install shell completions? [y/N] " REPLY
if [[ "$REPLY" =~ ^[Yy]$ ]]; then
    mkdir -p "$HOME/.zfunc" 2>/dev/null || true
    "$INSTALL_DIR/$BINARY_NAME" completions zsh > "$HOME/.zfunc/_$BINARY_NAME" 2>/dev/null || true
    mkdir -p /usr/local/etc/bash_completion.d 2>/dev/null || true
    "$INSTALL_DIR/$BINARY_NAME" completions bash > /usr/local/etc/bash_completion.d/"$BINARY_NAME" 2>/dev/null || true
    echo "[ok] Shell completions installed."
fi

echo ""
echo "=== Installation complete ==="
echo ""
echo "Usage:"
echo "  fs --help          Show all commands"
echo "  fs ls              List files"
echo "  fs usage           Disk usage analysis"
echo "  fs find <pattern>  Search for files"
echo "  fs system          System information"
echo "  fs serve           Start web UI"
echo ""
echo "If 'fs' is not found, restart your shell or run:"
echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
