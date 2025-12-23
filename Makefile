.PHONY: build test run clean fmt clippy

build:
	cargo build --release

test:
	cargo test --all

run:
	cargo run --bin node-monitor config.toml

clean:
	cargo clean

fmt:
	cargo fmt --all

clippy:
	cargo clippy --all -- -D warnings
