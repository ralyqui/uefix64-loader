#![no_std]
#![no_main]

mod acpi;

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

    let entry_offset = match fs.read(path.as_ref()) {
        Ok(kfile) => {
            uefi::println!("kernel size is {:?}", kfile.len());
            let f = xmas_elf::ElfFile::new(&kfile);

            if let Ok(f_content) = f {
                uefi::println!("Entry point is {}", f_content.header.pt2.entry_point());

                let header = f_content
                    .program_iter()
                    .find(|header| header.flags().is_execute())
                    .map(|h| h.offset());

                header
            } else {
                None
            }
        }
        Err(err) => {
            uefi::println!("couldn't read kernel, {}", err);
            None
        }
    };

    // let address = jmp_kernel(address);
}

fn jmp_kernel(address: u64) {}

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
