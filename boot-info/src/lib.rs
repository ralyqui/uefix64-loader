#![no_std]

pub type KernelEntry = extern "sysv64" fn(&BootInfo) -> !;

#[repr(C)]
pub struct BootInfo {
    pub rsdp_address: u64,
    pub framebuffer: Framebuffer,
    pub memory_map: MemoryMap,
}

#[repr(C)]
pub struct Framebuffer {
    pub address: u64,
    pub width: u32,
    pub height: u32,
    pub pixels_per_row: u32,
    pub pixel_format: PixelFormat,
}

#[repr(u32)]
pub enum PixelFormat {
    Rgb,
    Bgr,
}

#[repr(C)]
pub struct MemoryMap {
    pub address: u64,
    pub size: u64,
    pub descriptor_size: u64,
}
