use uefi::println;
use uefi::table::cfg::ConfigTableEntry;

const RSDP_XSDT_ADDRESS_OFFSET: usize = 24;
const TABLE_LENGTH_OFFSET: usize = 4;
const TABLE_HEADER_SIZE: usize = 36;

pub fn parse_acpi() {
    let Some(rsdp) = find_rsdp() else {
        println!("Couldn't find ACPI 2.0 RSDP");
        return;
    };

    unsafe {
        let xsdt = read::<u64>(rsdp, RSDP_XSDT_ADDRESS_OFFSET) as *const u8;
        let xsdt_length = read::<u32>(xsdt, TABLE_LENGTH_OFFSET) as usize;

        for entry_offset in (TABLE_HEADER_SIZE..xsdt_length).step_by(size_of::<u64>()) {
            let table = read::<u64>(xsdt, entry_offset) as *const u8;
            let signature = read::<[u8; 4]>(table, 0);
            println!("ACPI table {} at {:?}", signature.escape_ascii(), table);
        }
    }
}

fn find_rsdp() -> Option<*const u8> {
    uefi::system::with_config_table(|entries| {
        entries
            .iter()
            .find(|entry| entry.guid == ConfigTableEntry::ACPI2_GUID)
            .map(|entry| entry.address.cast())
    })
}

unsafe fn read<T: Copy>(base: *const u8, offset: usize) -> T {
    unsafe { base.add(offset).cast::<T>().read_unaligned() }
}
