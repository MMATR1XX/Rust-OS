#![no_std]
#![no_main]

use core::fmt::Write;
use core::panic::PanicInfo;
use limine::request::{
    FramebufferRequest, RequestsEndMarker, RequestsStartMarker,
};

#[used]
#[unsafe(link_section = ".requests_start_marker")]
static REQUESTS_START_MARKER: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".requests_end_marker")]
static REQUESTS_END_MARKER: RequestsEndMarker = RequestsEndMarker::new();

struct Serial;

impl Serial {
    unsafe fn out(port: u16, value: u8) {
        core::arch::asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }

    unsafe fn init() {
        unsafe {
            Self::out(0x3F9, 0x00);
            Self::out(0x3FB, 0x80);
            Self::out(0x3F8, 0x03);
            Self::out(0x3F9, 0x00);
            Self::out(0x3FB, 0x03);
            Self::out(0x3FA, 0xC7);
            Self::out(0x3FC, 0x0B);
        }
    }

    fn write_byte(byte: u8) {
        unsafe {
            // Wait until the UART transmit holding register is empty.
            for _ in 0..100_000 {
                let status: u8;
                core::arch::asm!(
                    "in al, dx",
                    in("dx") 0x3FDu16,
                    out("al") status,
                    options(nomem, nostack, preserves_flags)
                );
                if status & 0x20 != 0 {
                    Self::out(0x3F8, byte);
                    break;
                }
            }
        }
    }
}

impl Write for Serial {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            if b == b'\n' {
                Self::write_byte(b'\r');
            }
            Self::write_byte(b);
        }
        Ok(())
    }
}

fn halt() -> ! {
    loop {
        unsafe {
            core::arch::asm!("cli; hlt", options(nomem, nostack));
        }
    }
}

fn pixel(
    fb: &limine::framebuffer::Framebuffer,
    x: usize,
    y: usize,
    color: u32,
) {
    if x >= fb.width() as usize
        || y >= fb.height() as usize
        || fb.bpp() != 32
    {
        return;
    }

    let bytes_per_pixel = 4usize;
    let offset = y * fb.pitch() as usize + x * bytes_per_pixel;

    unsafe {
        let ptr = (fb.addr() as *mut u8).add(offset);

        // Limine's RGB framebuffer format is commonly BGRX.
        core::ptr::write_volatile(ptr.add(0), (color & 0xFF) as u8);
        core::ptr::write_volatile(ptr.add(1), ((color >> 8) & 0xFF) as u8);
        core::ptr::write_volatile(ptr.add(2), ((color >> 16) & 0xFF) as u8);
        core::ptr::write_volatile(ptr.add(3), 0);
    }
}

fn fill_rect(
    fb: &limine::framebuffer::Framebuffer,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    color: u32,
) {
    let max_x = (x + w).min(fb.width() as usize);
    let max_y = (y + h).min(fb.height() as usize);

    for py in y..max_y {
        for px in x..max_x {
            pixel(fb, px, py, color);
        }
    }
}

// Tiny 5x7 font for the characters used by the boot splash.
fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'R' => [30,17,17,30,20,18,17],
        b'U' => [17,17,17,17,17,17,14],
        b'S' => [15,16,16,14,1,1,30],
        b'T' => [31,4,4,4,4,4,4],
        b'O' => [14,17,17,17,17,17,14],
        b'G' => [14,17,16,23,17,17,15],
        b'A' => [14,17,17,31,17,17,17],
        b'M' => [17,27,21,21,17,17,17],
        b'I' => [14,4,4,4,4,4,14],
        b'N' => [17,25,21,19,17,17,17],
        b'E' => [31,16,16,30,16,16,31],
        b'B' => [30,17,17,30,17,17,30],
        b'0' => [14,17,19,21,25,17,14],
        b'.' => [0,0,0,0,0,12,12],
        b'1' => [4,12,4,4,4,4,14],
        b' ' => [0;7],
        _ => [31,17,1,2,4,0,4],
    }
}

fn draw_text(
    fb: &limine::framebuffer::Framebuffer,
    mut x: usize,
    y: usize,
    text: &[u8],
    scale: usize,
    color: u32,
) {
    for &ch in text {
        let rows = glyph(ch);

        for (ry, bits) in rows.iter().enumerate() {
            for rx in 0..5 {
                if bits & (1 << (4 - rx)) != 0 {
                    fill_rect(
                        fb,
                        x + rx * scale,
                        y + ry * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }

        x += 6 * scale;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    unsafe {
        Serial::init();
    }

    let mut serial = Serial;
    let _ = writeln!(serial, "\nRustOS 0.1 booting...");

    let response = FRAMEBUFFER_REQUEST.get_response();

    if let Some(response) = response {
        if let Some(fb) = response.framebuffers().next() {
            if fb.bpp() == 32 {
                let width = fb.width() as usize;
                let height = fb.height() as usize;

                fill_rect(&fb, 0, 0, width, height, 0x101827);

                // Simple blue accent band and centered boot branding.
                fill_rect(
                    &fb,
                    0,
                    height.saturating_sub(8),
                    width,
                    8,
                    0x29A6F6,
                );

                let title = b"RUSTOS";
                let scale = 8usize;
                let text_width = title.len() * 6 * scale;
                let x = width.saturating_sub(text_width) / 2;
                let y = height.saturating_sub(56) / 2;

                draw_text(&fb, x, y, title, scale, 0xFFFFFF);

                draw_text(
                    &fb,
                    x.saturating_sub(12),
                    y + 80,
                    b"GAMING EDITION 0.1",
                    2,
                    0x62C7FF,
                );

                let _ = writeln!(
                    serial,
                    "Framebuffer: {}x{} @ {} bpp",
                    fb.width(),
                    fb.height(),
                    fb.bpp()
                );
            } else {
                let _ = writeln!(
                    serial,
                    "Framebuffer is not 32 bpp; splash skipped."
                );
            }
        } else {
            let _ = writeln!(
                serial,
                "No framebuffer returned by bootloader."
            );
        }
    } else {
        let _ = writeln!(
            serial,
            "Framebuffer request returned no response."
        );
    }

    let _ = writeln!(
        serial,
        "RustOS kernel initialized. System halted safely."
    );

    halt()
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut serial = Serial;
    let _ = writeln!(serial, "KERNEL PANIC: {}", info);
    halt()
        }
        
