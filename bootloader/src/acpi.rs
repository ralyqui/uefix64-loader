use uefi::println;
use uefi::table::cfg::ConfigTableEntry;

pub fn parse_acpi() {
    let address: Option<*const core::ffi::c_void> = uefi::system::with_config_table(|slice| {
        for i in slice {
            match i.guid {
                // ConfigTableEntry::ACPI_GUID => return Some(i.address),
                ConfigTableEntry::ACPI2_GUID => return Some(i.address),
                guid => {
                    println!("Found {}", guid)
                }
            }
        }

        return None;
    });

    println!("{:?}", address);
}
