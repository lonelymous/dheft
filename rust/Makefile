# Változók
BINARY_NAME=dheft
TARGET_DIR=target

.PHONY: all build release run test check clippy fmt clean doc update help

all: check build

# --- Fejlesztés ---

# Gyors fordítás (debug mód, nincs optimalizáció)
build:
	cargo build

# Futtatás
run:
	cargo run

# Gyors szintaxis ellenőrzés (fordítás nélkül) - ez a leggyorsabb
check:
	cargo check

# --- Release ---

# Optimalizált build éles környezetre
release:
	@echo "Building release binary..."
	cargo build --release
	@echo "Binary location: $(TARGET_DIR)/release/$(BINARY_NAME)"

# --- Minőségbiztosítás ---

# Tesztek futtatása
test:
	cargo test

# Clippy: A Rust lintere (nagyon ajánlott!)
# Figyelmeztet, ha nem idiomatikus kódot írsz
clippy:
	cargo clippy -- -D warnings

# Kódformázás ellenőrzése
fmt-check:
	cargo fmt --all -- --check

# Kódformázás javítása
fmt:
	cargo fmt --all

# Dokumentáció generálása és megnyitása
doc:
	cargo doc --open

# --- Karbantartás ---

# Takarítás
clean:
	cargo clean

# Csomagok frissítése
update:
	cargo update

# --- Segítség ---
help:
	@echo "Rust Makefile parancsok:"
	@echo "  make run      - Program futtatása"
	@echo "  make build    - Debug build készítése"
	@echo "  make release  - Optimalizált release build készítése"
	@echo "  make test     - Tesztek futtatása"
	@echo "  make check    - Gyors szintaxis ellenőrzés"
	@echo "  make clippy   - Linter futtatása (javasolt!)"
	@echo "  make fmt      - Kód automatikus formázása"