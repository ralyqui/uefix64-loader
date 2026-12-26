# uefix64-loader

A hobby x86_64 UEFI bootloader written in Rust.

- Loads a fixed-address ELF kernel from the boot partition
- Lists ACPI tables
- Exits boot services
- Passes the framebuffer, memory map and RSDP address to the kernel

Includes a small test kernel that fills the screen grey.

## Run

Needs Rust and `qemu-system-x86_64`.

```sh
rustup target add x86_64-unknown-uefi x86_64-unknown-none
cargo xtask
```

## Use your own kernel

Link it as a non-PIE ELF at a free physical address, such as `0x200000`, and use `KernelEntry` from [`boot-info`](boot-info/src/lib.rs) as the entry point signature. Higher-half kernels are not supported.

## License

[MIT](LICENSE)
