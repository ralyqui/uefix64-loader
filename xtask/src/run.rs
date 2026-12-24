use anyhow::{Context, Result};
use fatfs::{FileSystem, FormatVolumeOptions, FsOptions, format_volume};
use fscommon::StreamSlice;
use gptman::{GPT, GPTPartitionEntry};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::process::Command;

const DISK_IMG_PATH: &str = "disk.img";
const BOOTLOADER_PATH: &str = "target/x86_64-unknown-uefi/debug/bootloader.efi";
const KERNEL_PATH: &str = "target/x86_64-unknown-none/debug/kernel";

fn main() -> Result<()> {
    build("build-bl", "Bootloader")?;
    build("build-kernel", "Kernel")?;
    create_disk_image(DISK_IMG_PATH)?;
    inject_bootloader(DISK_IMG_PATH, BOOTLOADER_PATH, KERNEL_PATH)?;

    run_qemu(DISK_IMG_PATH)?;
    Ok(())
}

fn build(cargo_alias: &str, name: &str) -> Result<()> {
    let status = Command::new("cargo")
        .arg(cargo_alias)
        .status()
        .context("Failed to run cargo build")?;

    if !status.success() {
        return Err(anyhow::anyhow!("{name} build failed"));
    }

    println!("{name} built");
    Ok(())
}

fn create_disk_image(path: &str) -> Result<()> {
    let mut f = File::create(path)?;
    let img_size = 128 * 1024 * 1024;
    f.set_len(img_size)?;

    let mut gpt = GPT::new_from(&mut f, 512, [0xaf; 16])?;

    let part_size_sectors = (62 * 1024 * 1024) / 512;
    let start_lba = gpt.header.first_usable_lba;

    gpt[1] = GPTPartitionEntry {
        partition_type_guid: [
            0x28, 0x73, 0x2a, 0xc1, 0x1f, 0xf8, 0xd2, 0x11, 0xba, 0x4b, 0x00, 0xa0, 0xc9, 0x3e,
            0xc9, 0x3b,
        ],
        unique_partition_guid: [0xbc; 16],
        starting_lba: start_lba,
        ending_lba: start_lba + part_size_sectors - 1,
        attribute_bits: 0,
        partition_name: "ESP".into(),
    };

    write_mbr(&f, &img_size)?;
    gpt.write_into(&mut f)?;

    println!("Disk created");
    Ok(())
}

fn write_mbr(mut f: &File, img_size: &u64) -> Result<()> {
    f.seek(SeekFrom::Start(0))?;
    let mut mbr = [0u8; 512];
    let size_lba = ((img_size / 512) - 1) as u32;

    mbr[450] = 0xEE;
    mbr[454] = 0x01;
    mbr[458..462].copy_from_slice(&size_lba.to_le_bytes());
    mbr[510] = 0x55;
    mbr[511] = 0xAA;

    f.write_all(&mbr)?;

    Ok(())
}

fn inject_bootloader(img_path: &str, efi_path: &str, kernel_path: &str) -> Result<()> {
    let mut f = OpenOptions::new().read(true).write(true).open(img_path)?;

    let (offset, size) = {
        let gpt = GPT::find_from(&mut f)?;
        let part = &gpt[1];

        if part.is_unused() {
            return Err(anyhow::anyhow!("Partition 1 is unused"));
        }

        (
            part.starting_lba * 512,
            (part.ending_lba - part.starting_lba + 1) * 512,
        )
    };

    let mut stream = StreamSlice::new(f, offset, offset + size)?;
    format_volume(&mut stream, FormatVolumeOptions::new())?;

    let fs = FileSystem::new(stream, FsOptions::new())?;
    let root = fs.root_dir();

    root.create_dir("EFI")?;
    root.create_dir("EFI/BOOT")?;

    let mut dest = root.create_file("EFI/BOOT/BOOTX64.EFI")?;
    let mut src = File::open(efi_path).context("Could not find compiled .efi binary")?;

    let mut buffer = Vec::new();
    src.read_to_end(&mut buffer)?;
    dest.write_all(&buffer)?;

    let mut dest_kernel = root.create_file("kernel.elf")?;
    let mut src_kernel =
        File::open(kernel_path).context("Could not find compiled kernel binary")?;

    let mut buffer = Vec::new();
    src_kernel.read_to_end(&mut buffer)?;
    dest_kernel.write_all(&buffer)?;

    let _ = dest.flush();
    println!("Finished fs setup with bootloader .efi");
    Ok(())
}

fn run_qemu(img_path: &str) -> Result<()> {
    Command::new("qemu-system-x86_64")
        .args([
            "-bios",
            "OVMF.fd",
            "-drive",
            &format!("format=raw,file={},file.locking=off", img_path),
            "-net",
            "none",
        ])
        .status()?;
    Ok(())
}
