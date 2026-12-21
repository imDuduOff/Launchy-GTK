.PHONY: build test check run website

build:
	cargo build --workspace

test:
	cargo test --workspace --exclude launchy-gtk

check:
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo check --workspace

run:
	cargo run -p launchy-gtk

website:
	python3 scripts/website/serve.py
