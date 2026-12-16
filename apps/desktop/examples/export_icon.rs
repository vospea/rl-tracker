//! Writes the app icon: `cargo run --example export_icon -- out.png 128`, or
//! `-- favicon.ico` for an .ico with 16, 32 and 48 px images.
fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "icon.png".into());
    if out.ends_with(".ico") {
        std::fs::write(&out, rl_tracker::icon::ico(&[16, 32, 48], rl_tracker::icon::Badge::None))?;
    } else {
        let size: u32 = args.next().map(|s| s.parse()).transpose()?.unwrap_or(128);
        let rgba = rl_tracker::icon::rgba(size, rl_tracker::icon::Badge::None);
        image::RgbaImage::from_raw(size, size, rgba).expect("icon size").save(&out)?;
    }
    println!("{out}");
    Ok(())
}
