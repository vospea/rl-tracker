//! Prints what Windows OCR sees in a screenshot: `cargo run --example ocr_probe -- shot.png`
fn main() -> anyhow::Result<()> {
    let path = std::env::args().nth(1).expect("usage: ocr_probe <png>");
    let img = image::open(&path)?.to_rgba8();
    println!("{}x{}", img.width(), img.height());
    let min_height: u32 = std::env::args().nth(2).map(|h| h.parse().unwrap()).unwrap_or(0);
    let started = std::time::Instant::now();
    let mut words = rl_tracker::ocr::recognize_scaled(&img, min_height)?;
    eprintln!("ocr took {:?}", started.elapsed());
    words.sort_by(|a, b| (a.center_y() as i32 / 20, a.x as i32).cmp(&(b.center_y() as i32 / 20, b.x as i32)));
    for w in words {
        println!("y{:>5.0} x{:>5.0} h{:>3.0}  {}", w.center_y(), w.x, w.h, w.text);
    }
    Ok(())
}
