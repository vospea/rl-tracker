//! Text recognition with the OCR engine built into Windows (Windows.Media.Ocr):
//! runs locally, nothing to install. Returns words with their positions.

use anyhow::{anyhow, Result};
use image::RgbaImage;

#[derive(Debug, Clone)]
pub struct Word {
    pub text: String,
    /// Bounding box in image pixels.
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Word {
    pub fn center_y(&self) -> f32 {
        self.y + self.h / 2.0
    }
}

/// Small text reads much better when scaled up: brings the image to at least
/// `min_height` pixels tall before OCR, and maps the positions back.
pub fn recognize_scaled(img: &RgbaImage, min_height: u32) -> Result<Vec<Word>> {
    let factor = min_height as f32 / img.height() as f32;
    if factor <= 1.05 {
        return recognize(img);
    }
    let (w, h) = ((img.width() as f32 * factor) as u32, (img.height() as f32 * factor) as u32);
    let big = image::imageops::resize(img, w, h, image::imageops::FilterType::CatmullRom);
    let mut words = recognize(&big)?;
    for word in &mut words {
        word.x /= factor;
        word.y /= factor;
        word.w /= factor;
        word.h /= factor;
    }
    Ok(words)
}

#[cfg(windows)]
pub fn recognize(img: &RgbaImage) -> Result<Vec<Word>> {
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;

    let (w, h) = img.dimensions();
    let max = OcrEngine::MaxImageDimension()?;
    if w > max || h > max {
        return Err(anyhow!("image too large for OCR ({w}x{h})"));
    }
    // RGBA -> BGRA, which the OCR engine accepts.
    let mut bgra = img.as_raw().clone();
    for px in bgra.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    let writer = DataWriter::new()?;
    writer.WriteBytes(&bgra)?;
    let buffer = writer.DetachBuffer()?;
    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Bgra8, w as i32, h as i32)?;

    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| anyhow!("no OCR language installed in Windows: {e}"))?;
    let result = engine.RecognizeAsync(&bitmap)?.join()?;

    let mut words = Vec::new();
    for line in result.Lines()? {
        for word in line.Words()? {
            let r = word.BoundingRect()?;
            words.push(Word { text: word.Text()?.to_string(), x: r.X, y: r.Y, w: r.Width, h: r.Height });
        }
    }
    Ok(words)
}

#[cfg(not(windows))]
pub fn recognize(_img: &RgbaImage) -> Result<Vec<Word>> {
    Err(anyhow!("OCR is only available on Windows"))
}
