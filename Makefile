APP := demo-rust-cli

.PHONY: run version build clean

run:
	cargo run

version:
	cargo run -- version

build:
	cargo build --release

clean:
	cargo clean
