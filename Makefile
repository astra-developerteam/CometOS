COMETOS_IMG = target/x86_64-unknown-none/debug/bootimage-cometos.bin
COMETOS_IMG_RELEASE = target/x86_64-unknown-none/release/bootimage-cometos.bin
COMETOS_ISO = target/cometos.iso
MKISO = target/mkiso.exe

.PHONY: all run iso clean

all:
	cargo bootimage

iso: all $(MKISO)
	$(MKISO) $(COMETOS_IMG) $(COMETOS_ISO)

$(MKISO): tools/mkiso.rs
	rustc tools/mkiso.rs -o $(MKISO)

run: all
	qemu-system-x86_64 -cdrom $(COMETOS_ISO) -serial mon:stdio

run-release:
	cargo bootimage --release
	qemu-system-x86_64 -drive format=raw,file=$(COMETOS_IMG_RELEASE) -serial mon:stdio

clean:
	cargo clean
	-rm -f $(COMETOS_ISO) $(MKISO)
