# RustOS Gaming Edition — 0.1

RustOS is an experimental, x86_64 UEFI-bootable operating-system kernel written in Rust.
This first milestone is deliberately small: boot through Limine, initialize a framebuffer,
draw a basic desktop-like splash screen, and report status over the serial port.

**This is an early kernel prototype, not yet a Windows replacement.** There is no process
scheduler, storage stack, networking, sound, GPU driver, game compatibility layer, or
FPS-boosting Gaming Mode yet. Those require substantial follow-on work and real hardware
testing. The design keeps the kernel small and avoids background services.

## Build requirements

On a Linux host (Ubuntu/Debian example):

```sh
sudo apt update
sudo apt install -y build-essential curl git xorriso mtools nasm
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
rustup target add x86_64-unknown-none --toolchain nightly
```

The build script downloads the Limine bootloader source/release from its upstream project.
An internet connection is required for the first build.

## Build a bootable ISO

```sh
chmod +x build.sh
./build.sh
```

If successful, the ISO will be at `build/RustOS.iso`.

## Test in QEMU

```sh
qemu-system-x86_64 -M q35 -m 256M -cdrom build/RustOS.iso \
  -serial stdio -boot d
```

To test UEFI boot, install `ovmf` and run (adjust firmware path if needed):

```sh
qemu-system-x86_64 -M q35 -m 256M -bios /usr/share/OVMF/OVMF_CODE.fd \
  -cdrom build/RustOS.iso -serial stdio
```

## Project structure

- `kernel/`: freestanding `no_std` Rust kernel.
- `limine/limine.conf`: boot menu entry.
- `linker.ld`: kernel linker layout.
- `build.sh`: compile kernel, fetch Limine, assemble ISO.

## Current implementation

- x86_64 freestanding Rust binary (`no_std`, `no_main`)
- Limine boot protocol and framebuffer request
- Basic framebuffer splash screen
- Serial debug output on COM1
- Panic handler that reports over serial and halts

## Performance principles

The prototype starts with no user-space services and no periodic background tasks.
That makes idle overhead very small, but it does **not** establish a measured RAM/CPU
footprint or guarantee higher game FPS. Later Gaming Mode work should use measured,
reversible policies: game-focused scheduling, reduced compositor work, bounded background
I/O, and power/thermal awareness. It must never disable thermal protections or essential
system tasks.

## Safety

Do not install this on your main PC or overwrite a disk. Test the ISO in QEMU/VirtualBox first.
This prototype does not include an installer or disk-writing code.
