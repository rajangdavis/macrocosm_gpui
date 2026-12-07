RUNNER_SIBLINGS = ../r2r

.PHONY: r2r-bin sync-fonts check-fast check-build check-compose build-compose run run-compose serve-mcp readme-shots dev vet-lock

# Per-app vetted lock: GPUI + composed MCP + native midir crates (zero Ruby).
VETTED := $(abspath vetted/Cargo.lock)
export R2R_LOCK := $(VETTED)
# Respect exec-runner's CARGO_TARGET_DIR when set; default to ../gpui_dsl/target locally.
CARGO_TARGET_DIR ?= $(abspath ../gpui_dsl/target)
export CARGO_TARGET_DIR
RUSTFLAGS ?= -Dwarnings
export RUSTFLAGS
R2R_BIN ?= $(if $(wildcard ../r2r/Cargo.toml),$(CARGO_TARGET_DIR)/debug/r2r,r2r)

r2r-bin:
	@if [ -f ../r2r/Cargo.toml ]; then \
		cargo build --quiet --manifest-path ../r2r/Cargo.toml --bin r2r --locked; \
	fi

# Copy commercial font binaries from sibling ../assets/ into fonts/ (gitignored).
sync-fonts:
	@if [ ! -d "../assets" ]; then \
		echo "sync-fonts: ../assets/ directory not found; skipping commercial font sync."; \
		exit 0; \
	fi
	mkdir -p fonts
	@if [ -d "../assets/OSAMU MONO Family (UPDATE ADDING MORE GLYPHS) - Font For Zula™" ]; then \
		cp "../assets/OSAMU MONO Family (UPDATE ADDING MORE GLYPHS) - Font For Zula™/OsamuMono-Light.ttf" fonts/; \
		cp "../assets/OSAMU MONO Family (UPDATE ADDING MORE GLYPHS) - Font For Zula™/OsamuMono-Regular.ttf" fonts/; \
		cp "../assets/OSAMU MONO Family (UPDATE ADDING MORE GLYPHS) - Font For Zula™/OsamuMono-Bold.ttf" fonts/; \
	else \
		echo "sync-fonts: Osamu Mono source dir missing under ../assets/"; \
	fi
	@if [ -d "../assets/GC Barcuda/TTF" ]; then \
		cp "../assets/GC Barcuda/TTF/GCBarcuda-Regular.ttf" fonts/; \
		cp "../assets/GC Barcuda/TTF/GCBarcuda-SemiBold.ttf" fonts/; \
		cp "../assets/GC Barcuda/TTF/GCBarcuda-Bold.ttf" fonts/; \
	else \
		echo "sync-fonts: GC Barcuda source dir missing under ../assets/"; \
	fi
	rm -f fonts/HNRowkaMono-*.ttf
	@if [ -f "../assets/Pixo BrandEarth Lisence/OpenType-TT/Pixo.ttf" ]; then \
		cp "../assets/Pixo BrandEarth Lisence/OpenType-TT/Pixo.ttf" fonts/; \
	else \
		echo "sync-fonts: Pixo source font missing under ../assets/"; \
	fi
	@if [ -d "../assets/Montase Mono/TTF" ]; then \
		cp "../assets/Montase Mono/TTF/MontaseMono-Regular.ttf" fonts/; \
		cp "../assets/Montase Mono/TTF/MontaseMono-Medium.ttf" fonts/; \
		cp "../assets/Montase Mono/TTF/MontaseMono-Bold.ttf" fonts/; \
	else \
		echo "sync-fonts: Montase Mono source dir missing under ../assets/"; \
	fi
	@if [ -d "../assets/CS-Caleb-Mono-Monospaced-Font/Regular" ]; then \
		cp "../assets/CS-Caleb-Mono-Monospaced-Font/Regular/CSCalebMono-Regular.ttf" fonts/; \
	else \
		echo "sync-fonts: CS Caleb Mono source dir missing under ../assets/"; \
	fi

# Fast native r2r check & emit of midi_rig, macrocosm, midi_mcp, and composed app.rbst.
check-fast: r2r-bin
	$(R2R_BIN) check midi_rig.rbst
	$(R2R_BIN) check macrocosm.rbst
	$(R2R_BIN) check midi_mcp.rbst
	$(R2R_BIN) build --emit-only midi_rig.rbst -o build/midi_rig
	$(R2R_BIN) build --emit-only app.rbst -o build/composed

# Emit the composed workspace (GPUI window + HTTP MCP server + native r2r-midir rig) and run cargo test --locked.
check-compose: r2r-bin $(VETTED)
	$(R2R_BIN) build --emit-only app.rbst -o build/composed
	cargo test --locked --manifest-path build/composed/Cargo.toml

build-compose: sync-fonts r2r-bin $(VETTED)
	$(R2R_BIN) build app.rbst -o build/composed

run-compose: sync-fonts build-compose
	$(CARGO_TARGET_DIR)/debug/macrocosm

serve-mcp: build-compose
	$(CARGO_TARGET_DIR)/debug/macrocosm serve

# Capture macOS Retina README screenshots from a running `make run-compose` window.
readme-shots:
	bash scripts/readme_shots.sh

# Regenerate this app's vetted lock from the native composed crate.
vet-lock: r2r-bin
	rm -rf build/dev-lock
	R2R_LOCK= $(R2R_BIN) build --emit-only app.rbst -o build/dev-lock
	cargo metadata --format-version 1 --manifest-path build/dev-lock/Cargo.toml > /dev/null
	mkdir -p vetted
	cp build/dev-lock/Cargo.lock vetted/Cargo.lock

$(VETTED):
	$(MAKE) vet-lock

# Standalone GPUI emit, cargo test --locked (laws + binding examples + midi_rig), and cargo build --locked.
check-build: sync-fonts r2r-bin $(VETTED)
	$(R2R_BIN) build --emit-only macrocosm.rbst -o build/macrocosm
	cargo test --locked --manifest-path build/macrocosm/Cargo.toml
	$(R2R_BIN) build macrocosm.rbst -o build/macrocosm

run: check-build
	$(CARGO_TARGET_DIR)/debug/macrocosm

dev:
	@echo "Native r2r dev hot-reload is not yet wired; run 'make run-compose' instead."
