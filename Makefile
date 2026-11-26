CC ?= cc
CFLAGS ?= -std=c11 -Wall -Wextra -Werror -O2
.PHONY: all test clean
all:
	cargo build --release
	mkdir -p build
	$(CC) $(CFLAGS) -Iinclude scripts/conformance-adapter.c -Ltarget/release -lportolan_c -o build/conformance-adapter
	$(CC) $(CFLAGS) -Iinclude examples/inspect.c -Ltarget/release -lportolan_c -o build/inspect
test: all
	$(CC) $(CFLAGS) -Iinclude tests/smoke.c -Ltarget/release -lportolan_c -o build/smoke
	LD_LIBRARY_PATH=target/release ./build/smoke
clean:
	cargo clean
	rm -rf build
