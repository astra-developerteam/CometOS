COMETOS_IMG = target/x86_64-unknown-none/debug/bootimage-cometos.bin
COMETOS_IMG_RELEASE = target/x86_64-unknown-none/release/bootimage-cometos.bin

.PHONY: all run clean

all:
	cargo bootimage

run: all
	qemu-system-x86_64 -drive format=raw,file=$(COMETOS_IMG) -serial mon:stdio

run-release:
	cargo bootimage --release
	qemu-system-x86_64 -drive format=raw,file=$(COMETOS_IMG_RELEASE) -serial mon:stdio

clean:
	cargo clean
