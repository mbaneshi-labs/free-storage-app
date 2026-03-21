#!/usr/bin/env bash
# Run this script to install fs to PATH immediately:
#   bash /Users/bm/free-storage-app/setup-path.sh
set -euo pipefail

mkdir -p "$HOME/.local/bin"
cp /Users/bm/free-storage-app/target/release/fs "$HOME/.local/bin/fs"
chmod +x /Users/bm/free-storage-app/install.sh

if ! grep -q 'export PATH="\$HOME/.local/bin:\$PATH"' "$HOME/.zshrc" 2>/dev/null; then
    echo '' >> "$HOME/.zshrc"
    echo '# Added by fs installer' >> "$HOME/.zshrc"
    echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$HOME/.zshrc"
    echo "Added ~/.local/bin to PATH in ~/.zshrc"
else
    echo "~/.local/bin already in PATH"
fi

export PATH="$HOME/.local/bin:$PATH"
echo "Installed: $(fs --help | head -1)"
echo "Done. Restart your shell or run: export PATH=\"\$HOME/.local/bin:\$PATH\""
