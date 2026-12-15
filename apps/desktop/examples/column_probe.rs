//! Prints OCR words in the MMR column area: `cargo run --example column_probe -- shot.png`
use image::imageops;
fn main() -> anyhow::Result<()> {
    let path = std::env::args().nth(1).expect("usage: column_probe <png>");
    let img = image::open(&path)?.to_rgba8();
    let (w, h) = img.dimensions();
    let (x0, y0) = ((w as f32 * 0.18) as u32, (h as f32 * 0.22) as u32);
    let (cw, ch) = ((w as f32 * 0.155) as u32, (h as f32 * 0.53) as u32);
    let crop = imageops::crop_imm(&img, x0, y0, cw, ch).to_image();
    let scale = (3.0 * 1440.0 / h as f32).max(1.0);
    let big = imageops::resize(&crop, (cw as f32 * scale) as u32, (ch as f32 * scale) as u32, imageops::FilterType::CatmullRom);
    big.save(std::env::temp_dir().join("column.png"))?;
    for (label, words) in [("color", rl_tracker::ocr::recognize(&big)?), ("table", rl_tracker::ocr::recognize_scaled(&img, 2160)?)] {
        println!("--- {label}");
        for word in words {
            let y = if label == "color" { word.center_y() / scale + y0 as f32 } else { word.center_y() };
            let x = if label == "color" { word.x / scale + x0 as f32 } else { word.x };
            if label == "table" && x > 900.0 * w as f32 / 2560.0 { continue; }
            println!("y{y:>6.0} x{x:>6.0}  {}", word.text);
        }
    }
    Ok(())
}
