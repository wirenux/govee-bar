mac:
	cargo build --release --target aarch64-apple-darwin
	cargo bundle --release --target aarch64-apple-darwin

intel:
	cargo build --release --target x86_64-apple-darwin
	cargo bundle --release --target x86_64-apple-darwin

clean:
	cargo clean

all: mac intel
