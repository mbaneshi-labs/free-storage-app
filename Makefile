.PHONY: build install test clean frontend

build:
	cargo build --release -p fs-tool

frontend:
	cd frontend && npm install && npm run build

build-all: frontend build

test:
	cargo test

install: build
	cp target/release/fs ~/.local/bin/fs
	@echo "Installed fs to ~/.local/bin/fs"
	@echo "Make sure ~/.local/bin is in your PATH"

clean:
	cargo clean
	rm -rf frontend/build frontend/.svelte-kit frontend/node_modules

completions:
	target/release/fs completions zsh > ~/.zfunc/_fs 2>/dev/null || true
	target/release/fs completions bash > /usr/local/etc/bash_completion.d/fs 2>/dev/null || true
	@echo "Shell completions installed"
