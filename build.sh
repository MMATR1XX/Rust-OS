#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
BUILD="$ROOT/build"
LIMINE_DIR="$BUILD/limine-src"
ISO_ROOT="$BUILD/iso-root"

command -v cargo >/dev/null || { echo "cargo not found"; exit 1; }
command -v xorriso >/dev/null || { echo "xorriso not found (install xorriso)"; exit 1; }
command -v make >/dev/null || { echo "make not found"; exit 1; }

mkdir -p "$BUILD"

if [ ! -d "$LIMINE_DIR" ]; then
  git clone https://github.com/limine-bootloader/limine.git --branch=v8.x-binary --depth=1 "$LIMINE_DIR"
fi

make -C "$LIMINE_DIR"

(
  cd "$ROOT/kernel"
  cargo +nightly build --release
)

rm -rf "$ISO_ROOT"
mkdir -p "$ISO_ROOT/boot/limine" "$ISO_ROOT/EFI/BOOT"
cp "$ROOT/limine/limine.conf" "$ISO_ROOT/limine.conf"
cp "$ROOT/kernel/target/x86_64-unknown-none/release/rustos-kernel" "$ISO_ROOT/boot/kernel.elf"

# Limine BIOS and UEFI boot files.
cp "$LIMINE_DIR/limine-bios.sys" "$ISO_ROOT/boot/limine/"
cp "$LIMINE_DIR/limine-bios-cd.bin" "$ISO_ROOT/boot/limine/"
cp "$LIMINE_DIR/limine-uefi-cd.bin" "$ISO_ROOT/boot/limine/"
cp "$LIMINE_DIR/BOOTX64.EFI" "$ISO_ROOT/EFI/BOOT/"
cp "$LIMINE_DIR/BOOTIA32.EFI" "$ISO_ROOT/EFI/BOOT/" 2>/dev/null || true

xorriso -as mkisofs \
  -R -r -J \
  -b boot/limine/limine-bios-cd.bin \
  -no-emul-boot -boot-load-size 4 -boot-info-table \
  --efi-boot boot/limine/limine-uefi-cd.bin \
  -efi-boot-part --efi-boot-image --protective-msdos-label \
  "$ISO_ROOT" -o "$BUILD/RustOS.iso"

"$LIMINE_DIR/limine" bios-install "$BUILD/RustOS.iso" 2>/dev/null || true
echo "Built: $BUILD/RustOS.iso"
