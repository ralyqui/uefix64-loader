#![no_std]
#![no_main]

extern crate alloc;

mod acpi;
mod elf;

#[global_allocator]
static GLOBAL_ALLOC: allocator::Allocator = allocator::Allocator;

use core::panic::PanicInfo;
use uefi::{Status, allocator, boot, entry};

fn load_kernel() {
    use uefi::CString16;

    let Ok(fs_proto) = uefi::boot::get_image_file_system(boot::image_handle()) else {
        uefi::println!("Couldn't get image fs");
        return;
    };

    let mut fs = uefi::fs::FileSystem::new(fs_proto);
    let path = "kernel.elf";
    let path: CString16 = CString16::try_from(path).unwrap();

    match fs.read(path.as_ref()) {
        Ok(kfile) => {
            uefi::println!("kernel size is {:?}", kfile.len());

            match elf::load(&kfile) {
                Ok(entry) => {
                    uefi::println!("Entry point is {:#x}", entry);
                    jmp_kernel(entry);
                }
                Err(err) => uefi::println!("couldn't load kernel, {}", err),
            }
        }
        Err(err) => {
            uefi::println!("couldn't read kernel, {}", err);
        }
    };
}

fn jmp_kernel(address: u64) -> ! {
    unsafe {
        core::arch::asm!("cli", options(nomem, nostack));

        let kernel_main: extern "C" fn() -> ! = core::mem::transmute(address);

        kernel_main();
    }
}

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    uefi::println!("booted");
    load_kernel();
    // acpi::parse_acpi();

    uefi::boot::stall(core::time::Duration::from_secs(999));

    return Status::SUCCESS;
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
