#![no_std]
#![no_main]

#[global_allocator]
static GLOBAL_ALLOC: allocator::Allocator = allocator::Allocator;

use core::panic::PanicInfo;
use uefi::{Status, allocator, entry};

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    log::info!("Boot success!");
    uefi::println!("booted");
    uefi::boot::stall(core::time::Duration::from_secs(10));

    return Status::SUCCESS;
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
