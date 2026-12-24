#![no_std]
#![no_main]

extern crate alloc;

mod acpi;
mod elf;
mod graphics;

#[global_allocator]
static GLOBAL_ALLOC: allocator::Allocator = allocator::Allocator;

use boot_info::{BootInfo, KernelEntry, MemoryMap};
use core::convert::Infallible;
use core::panic::PanicInfo;
use uefi::mem::memory_map::MemoryMap as _;
use uefi::{CString16, Status, allocator, boot, entry};

fn start_kernel() -> Result<Infallible, &'static str> {
    let rsdp = acpi::find_rsdp().ok_or("couldn't find ACPI 2.0 RSDP")?;
    acpi::parse_acpi(rsdp);

    let framebuffer = graphics::find_framebuffer()?;
    let entry_point = load_kernel()?;

    let memory_map = unsafe { boot::exit_boot_services(None) };
    let boot_info = BootInfo {
        rsdp_address: rsdp as u64,
        framebuffer,
        memory_map: MemoryMap {
            address: memory_map.buffer().as_ptr() as u64,
            size: memory_map.meta().map_size as u64,
            descriptor_size: memory_map.meta().desc_size as u64,
        },
    };

    jmp_kernel(entry_point, &boot_info)
}

fn load_kernel() -> Result<u64, &'static str> {
    let fs_proto =
        boot::get_image_file_system(boot::image_handle()).map_err(|_| "couldn't get image fs")?;
    let mut fs = uefi::fs::FileSystem::new(fs_proto);
    let path = CString16::try_from("kernel.elf").unwrap();

    let kfile = fs.read(path.as_ref()).map_err(|err| {
        uefi::println!("{}", err);
        "couldn't read kernel"
    })?;
    uefi::println!("kernel size is {:?}", kfile.len());

    let entry_point = elf::load(&kfile)?;
    uefi::println!("Entry point is {:#x}", entry_point);

    Ok(entry_point)
}

fn jmp_kernel(entry_point: u64, boot_info: &BootInfo) -> ! {
    unsafe {
        core::arch::asm!("cli", options(nomem, nostack));

        let kernel_main: KernelEntry = core::mem::transmute(entry_point);

        kernel_main(boot_info);
    }
}

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    uefi::println!("booted");
    let Err(err) = start_kernel();
    uefi::println!("couldn't start kernel, {}", err);

    uefi::boot::stall(core::time::Duration::from_secs(999));

    return Status::SUCCESS;
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
