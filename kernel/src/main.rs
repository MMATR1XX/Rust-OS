#[no_std]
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
        Self::out(0x3F9, 0x00);
        Self::out(0x3FB, 0x80);
        Self::out(0x3F8, 0x03);
        Self::out(0x3F9, 0x00);
        Self::out(0x3FB, 0x03);
        Self::out(0x3FA, 0xC7);
        Self::out(0x3FC, 0x0B);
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
        unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack)); }
    }
}

fn pixel(
    fb: &limine::framebuffer::Framebuffer,
    x: usize,
    y: usize,
    color: u32,
) {
    if x >= fb.width() as usize || y >= fb.height() as usize || fb.bpp() != 32 {
        return;
    }
    let bytes_per_pixel = 4usize;
    let offset = y * fb.pitch() as usize + x * bytes_per_pixel;
    unsafe {
        let ptr = (fb.addr() as *mut u8).add(offset);
        // Limine's RGB framebuffer format is commonly BGRX. Write a conservative
              b'.' => [0,0,0,0,0,12,12],
        b'1' => [4,12,4,4,4,4,14],
        b' ' => [0;7],
        _ => [31,17,1,2,4,0,4],
    }
}

fn draw_text(
    fb: &limine::framebuffer::Framebuffer,
    mut x: usize, y: usize, text: &[u8], scale: usize, color: u32,
) {
    for &ch in text {
        let rows = glyph(ch);
        for (ry, bits) in rows.iter().enumerate() {
            for rx in 0..5 {
                if bits & (1 << (4 - rx)) != 0 {
                    fill_rect(fb, x + rx * scale, y + ry * scale, scale, scale, color);
                }
            }
        }
        x += 6 * scale;
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    unsafe { Serial::init(); }
    let mut serial = Serial;
    let _ = writeln!(serial, "\nRustOS 0.1 
