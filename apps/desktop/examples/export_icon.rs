//! Writes the app icon as a PNG: `cargo run --example export_icon -- out.png 128`
fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "icon.png".into());
    let size: u32 = args.next().map(|s| s.parse()).transpose()?.unwrap_or(128);
    let rgba = rl_tracker::icon::rgba(size, rl_tracker::icon::Badge::None);
    image::RgbaImage::from_raw(size, size, rgba).expect("icon size").save(&out)?;
    println!("{out}");
    Ok(())
}
