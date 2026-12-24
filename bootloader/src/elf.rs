use alloc::vec::Vec;
use core::ops::Range;
use uefi::boot::{self, AllocateType, MemoryType, PAGE_SIZE};
use uefi::println;
use xmas_elf::ElfFile;
use xmas_elf::header::{Machine, Type as ElfType};
use xmas_elf::program::{ProgramHeader, Type as SegmentType};

struct Segment<'a> {
    memory: Range<u64>,
    data: &'a [u8],
}

impl<'a> Segment<'a> {
    fn parse(file: &'a [u8], header: &ProgramHeader) -> Result<Self, &'static str> {
        if header.file_size() > header.mem_size() {
            return Err("segment is larger in the file than in memory");
        }

        let memory = checked_range(header.virtual_addr(), header.mem_size())?;
        let file_range = checked_range(header.offset(), header.file_size())?;
        let data = file
            .get(file_range.start as usize..file_range.end as usize)
            .ok_or("segment is outside the kernel file")?;

        Ok(Self { memory, data })
    }

    unsafe fn copy_to_memory(&self) {
        let destination = self.memory.start as *mut u8;
        let memory_size = (self.memory.end - self.memory.start) as usize;
        let zeroed_size = memory_size - self.data.len();

        unsafe {
            destination.copy_from_nonoverlapping(self.data.as_ptr(), self.data.len());
            destination.add(self.data.len()).write_bytes(0, zeroed_size);
        }
    }
}

pub fn load(file: &[u8]) -> Result<u64, &'static str> {
    let elf = ElfFile::new(file)?;
    ensure_supported(&elf)?;

    let segments = parse_load_segments(&elf)?;
    let kernel_memory = enclosing_range(&segments)?;
    let entry_point = elf.header.pt2.entry_point();
    if !kernel_memory.contains(&entry_point) {
        return Err("entry point is outside the loaded segments");
    }

    allocate_pages_covering(&kernel_memory)?;
    for segment in &segments {
        unsafe { segment.copy_to_memory() };
    }

    Ok(entry_point)
}

fn ensure_supported(elf: &ElfFile) -> Result<(), &'static str> {
    if elf.header.pt2.machine().as_machine() != Machine::X86_64 {
        return Err("kernel is not x86_64");
    }
    if elf.header.pt2.type_().as_type() != ElfType::Executable {
        return Err("kernel must be linked at a fixed address, relocations are not supported");
    }
    Ok(())
}

fn parse_load_segments<'a>(elf: &ElfFile<'a>) -> Result<Vec<Segment<'a>>, &'static str> {
    elf.program_iter()
        .filter(|header| header.get_type() == Ok(SegmentType::Load) && header.mem_size() > 0)
        .map(|header| Segment::parse(elf.input, &header))
        .collect()
}

fn enclosing_range(segments: &[Segment]) -> Result<Range<u64>, &'static str> {
    let start = segments.iter().map(|segment| segment.memory.start).min();
    let end = segments.iter().map(|segment| segment.memory.end).max();

    start
        .zip(end)
        .map(|(start, end)| start..end)
        .ok_or("kernel has no loadable segments")
}

fn checked_range(start: u64, size: u64) -> Result<Range<u64>, &'static str> {
    let end = start.checked_add(size).ok_or("segment range overflows")?;
    Ok(start..end)
}

fn allocate_pages_covering(memory: &Range<u64>) -> Result<(), &'static str> {
    let page_size = PAGE_SIZE as u64;
    let first_page = memory.start - memory.start % page_size;
    let page_count = (memory.end - first_page).div_ceil(page_size) as usize;

    boot::allocate_pages(
        AllocateType::Address(first_page),
        MemoryType::LOADER_CODE,
        page_count,
    )
    .map(|_| ())
    .map_err(|err| {
        println!("couldn't allocate {page_count} pages at {first_page:#x}: {err}");
        "kernel load address is unavailable"
    })
}
