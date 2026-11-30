CC ?= cc
CXX ?= c++
CFLAGS ?= -std=c11 -Wall -Wextra -Werror -O2
RUST_LIB_DIR := $(CURDIR)/target/release
BUILD_DIR := $(CURDIR)/build
VERSION := $(shell sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
DIST_DIR := $(CURDIR)/dist

.PHONY: all test check fmt lint coverage abi-check conformance audit package-linux package-check release-check clean

all:
	cargo build --release --locked
	mkdir -p build
	$(CC) $(CFLAGS) -Iinclude scripts/conformance-adapter.c -Ltarget/release -lportolan_c -o build/conformance-adapter
	$(CC) $(CFLAGS) -Iinclude examples/inspect.c -Ltarget/release -lportolan_c -o build/inspect

test: all
	$(CC) $(CFLAGS) -Iinclude tests/smoke.c -Ltarget/release -lportolan_c -o build/smoke
	$(CC) $(CFLAGS) -Iinclude tests/native.c -Ltarget/release -lportolan_c -o build/native
	$(CXX) -std=c++17 -Wall -Wextra -Werror -O2 -Iinclude tests/cpp-smoke.cpp -Ltarget/release -lportolan_c -o build/cpp-smoke
	$(CC) $(CFLAGS) -Iinclude tests/smoke.c target/release/libportolan_c.a -ldl -lpthread -lm -o build/static-smoke
	LD_LIBRARY_PATH=target/release ./build/smoke
	LD_LIBRARY_PATH=target/release ./build/native
	LD_LIBRARY_PATH=target/release ./build/cpp-smoke
	./build/static-smoke
	cargo test --all-features --locked

fmt:
	cargo fmt --all --check

lint:
	cargo clippy --all-targets --all-features --locked -- -D warnings
	cargo clippy --all-targets --no-default-features --locked -- -D warnings

coverage:
	cargo llvm-cov --all-features --lib --tests --locked \
		--ignore-filename-regex 'src/dispatch.rs' \
		--fail-under-lines 85 --fail-under-regions 85 --summary-only

abi-check: all
	nm -D --defined-only target/release/libportolan_c.so | grep -q ' ptl_execute$$'
	nm -D --defined-only target/release/libportolan_c.so | grep -q ' ptl_catalog_open$$'
	nm -D --defined-only target/release/libportolan_c.so | grep -q ' ptl_write_plan_create$$'

conformance: all
	./scripts/run-conformance.sh

audit:
	cargo audit

package-linux: all
	bash scripts/package-linux.sh "$(VERSION)" "$(DIST_DIR)"

package-check: package-linux
	bash scripts/distribution-smoke.sh "$(DIST_DIR)/portolan-c-$(VERSION)-linux-x86_64.tar.gz"

release-check: check package-check

check: fmt lint test coverage abi-check conformance audit

clean:
	cargo clean
	rm -rf build
	rm -rf dist
