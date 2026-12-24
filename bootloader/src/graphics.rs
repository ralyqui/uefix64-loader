use boot_info::{Framebuffer, PixelFormat};
use uefi::boot::{self, OpenProtocolAttributes, OpenProtocolParams};
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat as GopPixelFormat};

pub fn find_framebuffer() -> Result<Framebuffer, &'static str> {
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>()
        .map_err(|_| "no graphics output found")?;
    let params = OpenProtocolParams {
        handle,
        agent: boot::image_handle(),
        controller: None,
    };

    let opened = unsafe {
        boot::open_protocol::<GraphicsOutput>(params, OpenProtocolAttributes::GetProtocol)
    };
    let mut gop = opened.map_err(|_| "couldn't open graphics output")?;

    let mode = gop.current_mode_info();
    let pixel_format = match mode.pixel_format() {
        GopPixelFormat::Rgb => PixelFormat::Rgb,
        GopPixelFormat::Bgr => PixelFormat::Bgr,
        _ => return Err("framebuffer pixel format is not supported"),
    };

    let (width, height) = mode.resolution();

    Ok(Framebuffer {
        address: gop.frame_buffer().as_mut_ptr() as u64,
        width: width as u32,
        height: height as u32,
        pixels_per_row: mode.stride() as u32,
        pixel_format,
    })
}
