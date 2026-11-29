use std::fs::{self, File};
use std::path::Path;

use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::imageops::{self, FilterType};
use image::{DynamicImage, ExtendedColorType, Rgba, RgbaImage};

const ICO_FRAME_SIZES: &[u32] = &[16, 24, 32, 48, 64, 128, 256];

pub(crate) fn save_ico(image: &DynamicImage, output_path: &Path) -> Result<(), String> {
    let mut frames = Vec::with_capacity(ICO_FRAME_SIZES.len());
    for &size in ICO_FRAME_SIZES {
        let resized = image.resize(size, size, FilterType::Lanczos3).to_rgba8();
        let mut canvas = RgbaImage::from_pixel(size, size, Rgba([0, 0, 0, 0]));
        let x = (size - resized.width()) / 2;
        let y = (size - resized.height()) / 2;
        imageops::overlay(&mut canvas, &resized, i64::from(x), i64::from(y));
        frames.push(
            IcoFrame::as_png(canvas.as_raw(), size, size, ExtendedColorType::Rgba8)
                .map_err(|error| format!("Could not encode an ICO image: {error}"))?,
        );
    }

    let output = File::create(output_path)
        .map_err(|error| format!("Could not create the ICO file: {error}"))?;
    if let Err(error) = IcoEncoder::new(output).encode_images(&frames) {
        let _ = fs::remove_file(output_path);
        return Err(format!("Could not write the ICO file: {error}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GenericImageView, ImageReader};
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TestDirectory(std::path::PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock should be after the Unix epoch")
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "multitool-ico-test-{}-{timestamp}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("test directory should be created");
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn converts_large_png_to_multi_size_ico() {
        let directory = TestDirectory::new();
        let input_path = directory.0.join("desktop-screenshot.png");
        let output_path = directory.0.join("desktop-screenshot.ico");
        let screenshot = RgbaImage::from_pixel(1920, 1080, Rgba([40, 100, 180, 255]));
        DynamicImage::ImageRgba8(screenshot)
            .save(&input_path)
            .expect("test PNG should be written");

        let image = ImageReader::open(&input_path)
            .expect("test PNG should open")
            .with_guessed_format()
            .expect("test PNG format should be detected")
            .decode()
            .expect("test PNG should decode");
        save_ico(&image, &output_path).expect("large PNG should convert to ICO");

        let bytes = fs::read(&output_path).expect("ICO output should be readable");
        let entry_count = u16::from_le_bytes([bytes[4], bytes[5]]);
        assert_eq!(entry_count as usize, ICO_FRAME_SIZES.len());

        for (index, &expected_size) in ICO_FRAME_SIZES.iter().enumerate() {
            let offset = 6 + index * 16;
            let width = if bytes[offset] == 0 {
                256
            } else {
                u32::from(bytes[offset])
            };
            let height = if bytes[offset + 1] == 0 {
                256
            } else {
                u32::from(bytes[offset + 1])
            };
            assert_eq!((width, height), (expected_size, expected_size));
        }

        let decoded = ImageReader::open(&output_path)
            .expect("ICO output should open")
            .with_guessed_format()
            .expect("ICO format should be detected")
            .decode()
            .expect("ICO output should decode");
        assert_eq!(decoded.dimensions(), (256, 256));
    }
}
