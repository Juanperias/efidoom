EFI := "target/x86_64-unknown-uefi/debug/efidoom.efi"
OVMF_DIR := "ovmf"

run: build ovmf
	mkdir -p esp/efi/boot
	cp {{EFI}} esp/efi/boot/bootx64.efi

	qemu-system-x86_64 \
		-drive if=pflash,format=raw,readonly=on,file={{OVMF_DIR}}/ovmf-code-x86_64.fd \
		-drive if=pflash,format=raw,readonly=on,file={{OVMF_DIR}}/ovmf-vars-x86_64.fd \
		-drive format=raw,file=fat:rw:esp \
		--enable-kvm \
		-serial mon:stdio \
		-cpu host

ovmf:
    test -d {{OVMF_DIR}} || (mkdir -p {{OVMF_DIR}} && curl -Lo {{OVMF_DIR}}/ovmf.tar.gz https://github.com/osdev0/edk2-ovmf-nightly/releases/latest/download/edk2-ovmf.tar.gz && tar -xvzf {{OVMF_DIR}}/ovmf.tar.gz -C {{OVMF_DIR}} --strip-components=1 && rm {{OVMF_DIR}}/ovmf.tar.gz)


build:
	cargo build --target x86_64-unknown-uefi

