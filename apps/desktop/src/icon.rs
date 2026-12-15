//! The app icon, drawn in code so the tray icon and the .exe icon (made by
//! build.rs, which includes this file) stay the same: three ascending bars on
//! a blue tile, plus an optional status dot for the tray.
#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    None,
    /// Connected to the game and uploading.
    Good,
    /// Needs attention: not linked, or uploads failing.
    Warn,
}

type Rgba = [f32; 4]; // premultiplied

const TILE: [u8; 3] = [0x33, 0x8c, 0xed];
const BARS: [u8; 3] = [0xff, 0xff, 0xff];
const GOOD: [u8; 3] = [0x0a, 0xac, 0x23];
const WARN: [u8; 3] = [0xf0, 0xa0, 0x20];
const SAMPLES: u32 = 4; // per axis, for anti-aliasing

/// RGBA pixels, `size` × `size`, rows top to bottom.
pub fn rgba(size: u32, badge: Badge) -> Vec<u8> {
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let mut acc = [0f32; 4];
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let x = (px as f32 + (sx as f32 + 0.5) / SAMPLES as f32) / size as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) / SAMPLES as f32) / size as f32;
                    let c = sample(x, y, badge);
                    for i in 0..4 {
                        acc[i] += c[i];
                    }
                }
            }
            let n = (SAMPLES * SAMPLES) as f32;
            let a = acc[3] / n;
            let un = |v: f32| if a > 0.0 { (v / n / a * 255.0).round().clamp(0.0, 255.0) as u8 } else { 0 };
            out.extend_from_slice(&[un(acc[0]), un(acc[1]), un(acc[2]), (a * 255.0).round() as u8]);
        }
    }
    out
}

/// Colour at one point (unit coordinates, y down).
fn sample(x: f32, y: f32, badge: Badge) -> Rgba {
    let mut c = [0.0; 4];
    if in_rounded_rect(x, y, 0.04, 0.04, 0.96, 0.96, 0.22) {
        c = solid(TILE);
    }
    // Ascending bars: a streak going up.
    for (i, top) in [0.56f32, 0.40, 0.22].iter().enumerate() {
        let x0 = 0.20 + i as f32 * 0.22;
        if in_rounded_rect(x, y, x0, *top, x0 + 0.16, 0.78, 0.04) {
            c = solid(BARS);
        }
    }
    let color = match badge {
        Badge::None => return c,
        Badge::Good => GOOD,
        Badge::Warn => WARN,
    };
    let d = ((x - 0.76).powi(2) + (y - 0.76).powi(2)).sqrt();
    if d <= 0.20 {
        solid(color)
    } else if d <= 0.27 {
        [0.0; 4] // transparent ring so the dot reads on any background
    } else {
        c
    }
}

fn solid([r, g, b]: [u8; 3]) -> Rgba {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}

fn in_rounded_rect(x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> bool {
    if x < x0 || x > x1 || y < y0 || y > y1 {
        return false;
    }
    let cx = x.clamp(x0 + r, x1 - r);
    let cy = y.clamp(y0 + r, y1 - r);
    (x - cx).powi(2) + (y - cy).powi(2) <= r * r
}

/// A Windows .ico with one 32-bit image per size (sizes up to 256).
pub fn ico(sizes: &[u32], badge: Badge) -> Vec<u8> {
    let images: Vec<Vec<u8>> = sizes.iter().map(|&s| bmp_entry(s, badge)).collect();
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (&s, img) in sizes.iter().zip(&images) {
        let dim = if s >= 256 { 0 } else { s as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        out.extend_from_slice(&(img.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += img.len() as u32;
    }
    for img in images {
        out.extend_from_slice(&img);
    }
    out
}

/// BITMAPINFOHEADER + bottom-up BGRA pixels + an empty AND mask.
fn bmp_entry(size: u32, badge: Badge) -> Vec<u8> {
    let px = rgba(size, badge);
    let mask_row = size.div_ceil(32) * 4;
    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // colour + mask
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&(size * size * 4 + mask_row * size).to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    for row in (0..size).rev() {
        for col in 0..size {
            let i = ((row * size + col) * 4) as usize;
            out.extend_from_slice(&[px[i + 2], px[i + 1], px[i], px[i + 3]]);
        }
    }
    out.extend(std::iter::repeat_n(0u8, (mask_row * size) as usize));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_tile_bars_and_badge() {
        let px = rgba(32, Badge::Good);
        let at = |x: u32, y: u32| &px[((y * 32 + x) * 4) as usize..][..4];
        assert_eq!(at(0, 0)[3], 0, "corner is transparent");
        assert_eq!(at(4, 4)[..3], TILE, "tile");
        assert_eq!(at(8, 22)[..3], BARS, "first bar");
        assert_eq!(at(24, 24)[..3], GOOD, "badge");
        let ico = ico(&[16, 256], Badge::None);
        assert_eq!(&ico[..6], &[0, 0, 1, 0, 2, 0]);
    }
}
