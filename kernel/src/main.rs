#![no_std]
#![no_main]

use boot_info::{BootInfo, Framebuffer, KernelEntry};
use core::panic::PanicInfo;

const BACKGROUND: u32 = 0x00404040;
const _: KernelEntry = _start;

#[unsafe(no_mangle)]
pub extern "sysv64" fn _start(boot_info: &BootInfo) -> ! {
    fill_screen(&boot_info.framebuffer, BACKGROUND);

    loop {}
}

fn fill_screen(framebuffer: &Framebuffer, color: u32) {
    let pixels = framebuffer.address as *mut u32;
    let pixel_count = framebuffer.pixels_per_row as usize * framebuffer.height as usize;

    for index in 0..pixel_count {
        unsafe { pixels.add(index).write_volatile(color) };
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
