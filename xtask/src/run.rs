use anyhow::{Context, Result};
use fatfs::{FileSystem, FormatVolumeOptions, FsOptions, format_volume};
use fscommon::StreamSlice;
use gpt::{GptConfig, partition_types};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::process::Command;

const DISK_IMG_PATH: &str = "disk.img";

fn main() -> Result<()> {
    build_bootloader()?;
    create_disk_image(DISK_IMG_PATH)?;
    inject_bootloader(
        DISK_IMG_PATH,
        "target/x86_64-unknown-uefi/debug/bootloader.efi",
    )?;
    run_qemu(DISK_IMG_PATH)?;
    Ok(())
}

fn build_bootloader() -> Result<()> {
    let status = Command::new("cargo")
        .args(["build-bl"])
        .status()
        .context("Failed to run cargo build")?;

    if !status.success() {
        return Err(anyhow::anyhow!("Bootloader build failed"));
    }

    println!("Bootloader built");
    Ok(())
}

fn create_disk_image(path: &str) -> Result<()> {
    let f = File::create(path)?;
    f.set_len(128 * 1024 * 1024)?;

    let mut gpt = GptConfig::new()
        .writable(true)
        .initialized(false)
        .create_from_device(Box::new(f), None)?;

    gpt.add_partition("ESP", 62 * 1024 * 1024, partition_types::EFI, 0, None)?;
    gpt.write()?;

    println!("Disk created");
    Ok(())
}

fn inject_bootloader(img_path: &str, efi_path: &str) -> Result<()> {
    let mut f = OpenOptions::new().read(true).write(true).open(img_path)?;

    let (offset, size) = {
        let gpt = GptConfig::new().open_from_device(Box::new(&f))?;
        let part = gpt
            .partitions()
            .get(&1)
            .context("Partition table is empty")?;
        (
            part.first_lba * 512,
            (part.last_lba - part.first_lba + 1) * 512,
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

    println!("Finished fs setup with bootloader .efi");
    Ok(())
}

fn run_qemu(img_path: &str) -> Result<()> {
    Command::new("qemu-system-x86_64")
        .args([
            "-bios",
            "OVMF.fd",
            "-drive",
            &format!("format=raw,file={}", img_path),
            "-net",
            "none",
        ])
        .status()?;
    Ok(())
}
