//! Windows branding resource for RyftCode.
//!
//! GPUI's `windows-manifest` feature supplies its own application manifest. This
//! script links a separate PE resource containing only the application icon, so
//! it never replaces or rewrites that manifest.

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/brand/ryftcode-mark.svg");

    #[cfg(target_os = "windows")]
    compile_windows_icon()
        .unwrap_or_else(|error| panic!("unable to compile RyftCode icon resource: {error}"));
}

#[cfg(target_os = "windows")]
fn compile_windows_icon() -> io::Result<()> {
    let output =
        PathBuf::from(env::var_os("OUT_DIR").ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "OUT_DIR is not set by Cargo")
        })?);
    let icon = output.join("ryftcode.ico");
    let resource_script = output.join("ryftcode.rc");
    let resource = output.join("ryftcode.res");

    write_icon(&icon)?;
    let escaped_icon = icon.display().to_string().replace('\\', "\\\\");
    fs::write(&resource_script, format!("1 ICON \"{escaped_icon}\"\n"))?;

    let compiler = resource_compiler();
    let status = Command::new(&compiler)
        .arg("/nologo")
        .arg(format!("/fo{}", resource.display()))
        .arg(&resource_script)
        .status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "{} exited with {status}",
            compiler.display()
        )));
    }

    // MSVC's linker accepts .res files as direct input. GPUI links its manifest
    // separately, so both resources are retained in the executable.
    println!("cargo:rustc-link-arg={}", resource.display());
    Ok(())
}

#[cfg(target_os = "windows")]
fn resource_compiler() -> PathBuf {
    if let Some(compiler) = env::var_os("RC") {
        return PathBuf::from(compiler);
    }
    if let Some(fxc) = env::var_os("GPUI_FXC_PATH") {
        let sibling = PathBuf::from(fxc).with_file_name("rc.exe");
        if sibling.is_file() {
            return sibling;
        }
    }
    PathBuf::from("rc.exe")
}

#[cfg(target_os = "windows")]
fn write_icon(path: &Path) -> io::Result<()> {
    // A compact, original rasterization of assets/brand/ryftcode-mark.svg. ICO
    // contains the sizes Windows selects for taskbar, Start, and high-DPI uses.
    const SIZES: [u32; 4] = [16, 32, 48, 256];
    let images: Vec<Vec<u8>> = SIZES.into_iter().map(icon_bitmap).collect();
    let header_len = 6 + images.len() * 16;
    let mut file = Vec::with_capacity(header_len + images.iter().map(Vec::len).sum::<usize>());
    file.extend_from_slice(&0u16.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&(images.len() as u16).to_le_bytes());

    let mut offset = header_len as u32;
    for (size, image) in SIZES.into_iter().zip(&images) {
        file.push(if size == 256 { 0 } else { size as u8 });
        file.push(if size == 256 { 0 } else { size as u8 });
        file.push(0);
        file.push(0);
        file.extend_from_slice(&1u16.to_le_bytes());
        file.extend_from_slice(&32u16.to_le_bytes());
        file.extend_from_slice(&(image.len() as u32).to_le_bytes());
        file.extend_from_slice(&offset.to_le_bytes());
        offset += image.len() as u32;
    }
    for image in images {
        file.extend_from_slice(&image);
    }
    fs::File::create(path)?.write_all(&file)
}

#[cfg(target_os = "windows")]
fn icon_bitmap(size: u32) -> Vec<u8> {
    let pixel_count = (size * size) as usize;
    let mask_stride = (size.div_ceil(32) * 4) as usize;
    let mut bitmap = Vec::with_capacity(40 + pixel_count * 4 + mask_stride * size as usize);
    bitmap.extend_from_slice(&40u32.to_le_bytes());
    bitmap.extend_from_slice(&(size as i32).to_le_bytes());
    bitmap.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    bitmap.extend_from_slice(&1u16.to_le_bytes());
    bitmap.extend_from_slice(&32u16.to_le_bytes());
    bitmap.extend_from_slice(&0u32.to_le_bytes());
    bitmap.extend_from_slice(&(pixel_count as u32 * 4).to_le_bytes());
    bitmap.extend_from_slice(&[0; 16]);

    let mut alpha = vec![false; pixel_count];
    for y in 0..size {
        let source_y = size - 1 - y;
        for x in 0..size {
            let nx = (x as f32 + 0.5) / size as f32;
            let ny = (source_y as f32 + 0.5) / size as f32;
            let index = (source_y * size + x) as usize;
            let inside = rounded_square(nx, ny);
            alpha[index] = inside;
            let bolt = inside && in_polygon(nx, ny);
            let border = inside && !rounded_square_inset(nx, ny, 1.0 / size as f32);
            let (red, green, blue) = if bolt {
                (0xff, 0x57, 0x22)
            } else if border {
                (0x26, 0x26, 0x26)
            } else {
                (0x10, 0x10, 0x10)
            };
            // DIB XOR bitmap rows are stored bottom-up in BGRA order.
            bitmap.extend_from_slice(&[blue, green, red, if inside { 0xff } else { 0 }]);
        }
    }
    for y in 0..size {
        let source_y = size - 1 - y;
        let mut row = vec![0u8; mask_stride];
        for x in 0..size {
            if !alpha[(source_y * size + x) as usize] {
                row[(x / 8) as usize] |= 0x80 >> (x % 8);
            }
        }
        bitmap.extend_from_slice(&row);
    }
    bitmap
}

#[cfg(target_os = "windows")]
fn rounded_square(x: f32, y: f32) -> bool {
    rounded_square_inset(x, y, 0.0)
}

#[cfg(target_os = "windows")]
fn rounded_square_inset(x: f32, y: f32, inset: f32) -> bool {
    let left = 0.07 + inset;
    let right = 0.93 - inset;
    let radius = (0.17 - inset).max(0.0);
    let nearest_x = x.clamp(left + radius, right - radius);
    let nearest_y = y.clamp(left + radius, right - radius);
    let dx = x - nearest_x;
    let dy = y - nearest_y;
    dx * dx + dy * dy <= radius * radius
}

#[cfg(target_os = "windows")]
fn in_polygon(x: f32, y: f32) -> bool {
    // The mark follows the original angular bolt in ryftcode-mark.svg.
    const POINTS: [(f32, f32); 6] = [
        (0.555, 0.083),
        (0.217, 0.542),
        (0.463, 0.542),
        (0.446, 0.917),
        (0.783, 0.458),
        (0.537, 0.458),
    ];
    let mut contained = false;
    let mut previous = POINTS[POINTS.len() - 1];
    for current in POINTS {
        let (xi, yi) = current;
        let (xj, yj) = previous;
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            contained = !contained;
        }
        previous = current;
    }
    contained
}
