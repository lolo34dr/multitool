use super::*;
use image::{DynamicImage, GenericImageView, Rgba, RgbaImage};
use std::collections::HashSet;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "multitool-conversion-test-{}-{timestamp}",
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

fn output_values(formats: &[FormatOption]) -> Vec<&str> {
    formats.iter().map(|format| format.value.as_str()).collect()
}

#[test]
fn unsupported_files_can_still_be_archived() {
    let (category, formats, message) = formats_for_file_with_capabilities("exe", false, false);

    assert_eq!(category, "other");
    assert_eq!(output_values(&formats), ["zip", "tar.gz"]);
    assert!(message.is_some());
}

#[test]
fn media_without_ffmpeg_can_still_be_archived() {
    let (category, formats, message) = formats_for_file_with_capabilities("mp4", false, false);

    assert_eq!(category, "video");
    assert_eq!(output_values(&formats), ["zip", "tar.gz"]);
    assert!(message.is_some_and(|message| message.contains("FFmpeg")));
}

#[test]
fn documents_without_libreoffice_can_still_be_archived() {
    let (category, formats, message) = formats_for_file_with_capabilities("docx", false, false);

    assert_eq!(category, "document");
    assert_eq!(output_values(&formats), ["zip", "tar.gz"]);
    assert!(message.is_some_and(|message| message.contains("LibreOffice")));
}

#[test]
fn image_options_omit_the_input_format_and_keep_archives() {
    let (category, formats, message) = formats_for_file_with_capabilities("png", false, false);
    let values = output_values(&formats);

    assert_eq!(category, "image");
    assert!(!values.contains(&"png"));
    assert!(values.contains(&"jpg"));
    assert!(values.contains(&"ico"));
    assert!(values.contains(&"zip"));
    assert!(values.contains(&"tar.gz"));
    assert!(message.is_none());
}

#[test]
fn archive_inputs_offer_extraction_without_other_dependencies() {
    for extension in ["zip", "tgz", "tar.gz"] {
        let (category, formats, message) =
            formats_for_file_with_capabilities(extension, false, false);

        assert_eq!(category, "archive");
        assert_eq!(output_values(&formats), ["extract"]);
        assert!(message.is_none());
    }
}

#[test]
fn document_output_name_matches_libreoffice_output() {
    assert_eq!(
        output_file_name(Path::new("annual-report.docx"), "pdf"),
        "annual-report.pdf"
    );
}

#[test]
fn converts_a_text_document_to_pdf_when_libreoffice_is_installed() {
    if libreoffice_path().is_none() {
        eprintln!("Skipping document smoke test because LibreOffice is not installed.");
        return;
    }

    let directory = TestDirectory::new();
    let input_path = directory.0.join("conversion-smoke-test.txt");
    let output_directory = directory.0.join("output");
    fs::create_dir_all(&output_directory).expect("output directory should be created");
    fs::write(&input_path, "MultiTool document conversion smoke test\n")
        .expect("test document should be written");

    for format in ["pdf", "docx", "odt", "rtf", "html"] {
        let output_path = convert_document(&input_path, &output_directory, format)
            .unwrap_or_else(|error| panic!("TXT to {format} should work: {error}"));
        assert_eq!(
            output_path.file_name().unwrap().to_string_lossy(),
            format!("conversion-smoke-test-converted.{format}")
        );
        let bytes = fs::read(output_path).expect("converted document should be readable");
        match format {
            "pdf" => assert!(bytes.starts_with(b"%PDF-")),
            "docx" | "odt" => assert!(bytes.starts_with(b"PK")),
            "rtf" => assert!(bytes.starts_with(b"{\\rtf")),
            "html" => assert!(String::from_utf8_lossy(&bytes).contains("<html")),
            _ => unreachable!(),
        }
    }
}

#[test]
fn converts_between_all_supported_image_formats() {
    let directory = TestDirectory::new();
    let input_path = directory.0.join("image-fixture.png");
    let output_directory = directory.0.join("images");
    fs::create_dir_all(&output_directory).expect("output directory should be created");
    let pixels = RgbaImage::from_pixel(48, 32, Rgba([120, 80, 200, 255]));
    DynamicImage::ImageRgba8(pixels)
        .save(&input_path)
        .expect("PNG fixture should be written");

    for format in ["png", "jpg", "webp", "gif", "bmp", "tiff", "ico"] {
        let output_path = convert_image(&input_path, &output_directory, format)
            .unwrap_or_else(|error| panic!("PNG to {format} should work: {error}"));
        assert!(output_path.is_file(), "{format} output should exist");
        let decoded = ImageReader::open(&output_path)
            .expect("image output should open")
            .with_guessed_format()
            .expect("image output format should be detected")
            .decode()
            .unwrap_or_else(|error| panic!("{format} output should decode: {error}"));
        if format == "ico" {
            assert_eq!(decoded.dimensions(), (256, 256));
        } else {
            assert_eq!(decoded.dimensions(), (48, 32));
        }

        let png_path = convert_image(&output_path, &output_directory, "png")
            .unwrap_or_else(|error| panic!("{format} to PNG should work: {error}"));
        let decoded = ImageReader::open(png_path)
            .expect("round-trip PNG should open")
            .with_guessed_format()
            .expect("round-trip PNG format should be detected")
            .decode()
            .expect("round-trip PNG should decode");
        assert!(decoded.width() > 0 && decoded.height() > 0);
    }
}

#[test]
fn creates_and_extracts_zip_and_tar_gz_archives() {
    let directory = TestDirectory::new();
    let input_path = directory.0.join("notes.txt");
    let archive_directory = directory.0.join("archives");
    fs::create_dir_all(&archive_directory).expect("archive directory should be created");
    fs::write(&input_path, "archive round-trip test\n").expect("input should be written");

    let zip_path = create_zip(&input_path, &archive_directory).expect("ZIP should be created");
    let tar_path =
        create_tar_gz(&input_path, &archive_directory).expect("TAR.GZ should be created");
    let zip_output = directory.0.join("zip-output");
    let tar_output = directory.0.join("tar-output");
    fs::create_dir_all(&zip_output).expect("ZIP output should be created");
    fs::create_dir_all(&tar_output).expect("TAR output should be created");

    extract_zip(&zip_path, &zip_output).expect("ZIP should extract");
    extract_tar_gz(&tar_path, &tar_output).expect("TAR.GZ should extract");
    assert_eq!(
        fs::read(zip_output.join("notes.txt")).expect("extracted ZIP file should be readable"),
        b"archive round-trip test\n"
    );
    assert_eq!(
        fs::read(tar_output.join("notes.txt")).expect("extracted TAR.GZ file should be readable"),
        b"archive round-trip test\n"
    );
}

#[test]
fn rejects_zip_path_traversal() {
    let directory = TestDirectory::new();
    let archive_path = directory.0.join("malicious.zip");
    let file = File::create(&archive_path).expect("ZIP should be created");
    let mut archive = ZipWriter::new(file);
    archive
        .start_file("../escaped.txt", SimpleFileOptions::default())
        .expect("malicious ZIP entry should be created for the test");
    archive
        .write_all(b"outside")
        .expect("ZIP fixture content should be written");
    archive.finish().expect("ZIP fixture should be finalized");
    let destination = directory.0.join("zip-output");
    fs::create_dir_all(&destination).expect("destination should be created");

    let error = extract_zip(&archive_path, &destination)
        .expect_err("ZIP path traversal should be rejected");
    assert!(error.contains("escapes the extraction folder"));
    assert!(!directory.0.join("escaped.txt").exists());
}

#[test]
fn rejects_tar_path_traversal() {
    let directory = TestDirectory::new();
    let archive_path = directory.0.join("malicious.tar.gz");
    let mut archive = tar::Builder::new(Vec::new());
    let content = b"outside";
    let mut header = tar::Header::new_gnu();
    header.set_size(content.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    archive
        .append_data(&mut header, "safe.txt", &content[..])
        .expect("TAR fixture entry should be created");
    let mut tar_bytes = archive
        .into_inner()
        .expect("TAR archive should be finalized");
    let malicious_path = b"../escaped.txt";
    tar_bytes[..100].fill(0);
    tar_bytes[..malicious_path.len()].copy_from_slice(malicious_path);
    tar_bytes[148..156].fill(b' ');
    let checksum: u64 = tar_bytes[..512].iter().map(|byte| u64::from(*byte)).sum();
    let checksum_field = format!("{checksum:06o}\0 ");
    assert_eq!(checksum_field.len(), 8);
    tar_bytes[148..156].copy_from_slice(checksum_field.as_bytes());
    let file = File::create(&archive_path).expect("TAR.GZ should be created");
    let mut encoder = GzEncoder::new(file, Compression::default());
    encoder
        .write_all(&tar_bytes)
        .expect("malicious TAR should be compressed");
    encoder.finish().expect("GZIP archive should be finalized");
    let destination = directory.0.join("tar-output");
    fs::create_dir_all(&destination).expect("destination should be created");

    let error = extract_tar_gz(&archive_path, &destination)
        .expect_err("TAR path traversal should be rejected");
    assert!(error.contains("escapes the extraction folder"));
    assert!(!directory.0.join("escaped.txt").exists());
}

fn available_ffmpeg_encoders(ffmpeg: &Path) -> HashSet<String> {
    let output = Command::new(ffmpeg)
        .args(["-hide_banner", "-encoders"])
        .output()
        .expect("FFmpeg encoders should be listed");
    assert!(output.status.success(), "FFmpeg should list its encoders");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_whitespace().nth(1))
        .map(str::to_string)
        .collect()
}

fn assert_ffmpeg_can_decode(ffmpeg: &Path, path: &Path) {
    let output = Command::new(ffmpeg)
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(path)
        .args(["-f", "null", "-"])
        .output()
        .expect("FFmpeg should decode converted media");
    assert!(
        output.status.success(),
        "{} should decode: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn converts_audio_formats_with_available_ffmpeg_encoders() {
    let Some(ffmpeg) = find_program("ffmpeg") else {
        eprintln!("Skipping media smoke test because FFmpeg is not installed.");
        return;
    };
    let encoders = available_ffmpeg_encoders(&ffmpeg);
    let directory = TestDirectory::new();
    let input_path = directory.0.join("tone.wav");
    let output_directory = directory.0.join("audio-output");
    fs::create_dir_all(&output_directory).expect("output directory should be created");
    let generated = Command::new(&ffmpeg)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=1000:duration=0.25",
            "-c:a",
            "pcm_s16le",
        ])
        .arg(&input_path)
        .output()
        .expect("FFmpeg should create the WAV fixture");
    assert!(
        generated.status.success(),
        "WAV fixture should be generated"
    );

    let conversions = [
        ("mp3", "libmp3lame"),
        ("wav", "pcm_s16le"),
        ("flac", "flac"),
        ("ogg", "libvorbis"),
        ("opus", "libopus"),
        ("aac", "aac"),
        ("m4a", "aac"),
    ];
    let mut tested = 0;
    for (format, encoder) in conversions {
        if !encoders.contains(encoder) {
            continue;
        }
        let output_path =
            convert_media_with_ffmpeg(&ffmpeg, &input_path, &output_directory, format)
                .unwrap_or_else(|error| panic!("WAV to {format} should work: {error}"));
        assert!(fs::metadata(&output_path).unwrap().len() > 0);
        assert_ffmpeg_can_decode(&ffmpeg, &output_path);
        tested += 1;
    }
    assert!(tested > 0, "at least one audio encoder should be available");
}

#[test]
fn converts_video_formats_with_available_ffmpeg_encoders() {
    let Some(ffmpeg) = find_program("ffmpeg") else {
        eprintln!("Skipping video smoke test because FFmpeg is not installed.");
        return;
    };
    let encoders = available_ffmpeg_encoders(&ffmpeg);
    let directory = TestDirectory::new();
    let input_path = directory.0.join("test-video.mkv");
    let output_directory = directory.0.join("video-output");
    fs::create_dir_all(&output_directory).expect("output directory should be created");
    let generated = Command::new(&ffmpeg)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=64x64:rate=10:duration=0.4",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=1000:duration=0.4",
            "-c:v",
            "mpeg4",
            "-c:a",
            "pcm_s16le",
            "-pix_fmt",
            "yuv420p",
            "-shortest",
        ])
        .arg(&input_path)
        .output()
        .expect("FFmpeg should create the video fixture");
    assert!(
        generated.status.success(),
        "video fixture should be generated"
    );

    let conversions: &[(&str, &[&str])] = &[
        ("mp4", &["libx264", "aac"]),
        ("webm", &["libvpx-vp9", "libopus"]),
        ("mkv", &["libx264", "aac"]),
        ("mov", &["libx264", "aac"]),
        ("avi", &["libx264", "aac"]),
        ("gif", &["gif"]),
    ];
    let mut tested = 0;
    for (format, required_encoders) in conversions {
        if !required_encoders
            .iter()
            .all(|encoder| encoders.contains(*encoder))
        {
            continue;
        }
        let output_path =
            convert_media_with_ffmpeg(&ffmpeg, &input_path, &output_directory, format)
                .unwrap_or_else(|error| panic!("MKV to {format} should work: {error}"));
        assert!(fs::metadata(&output_path).unwrap().len() > 0);
        assert_ffmpeg_can_decode(&ffmpeg, &output_path);
        tested += 1;
    }
    assert!(tested > 0, "at least one video encoder should be available");

    let audio_conversions = [
        ("mp3", "libmp3lame"),
        ("wav", "pcm_s16le"),
        ("flac", "flac"),
        ("ogg", "libvorbis"),
        ("opus", "libopus"),
        ("aac", "aac"),
        ("m4a", "aac"),
    ];
    for (format, encoder) in audio_conversions {
        if !encoders.contains(encoder) {
            continue;
        }
        let output_path =
            convert_media_with_ffmpeg(&ffmpeg, &input_path, &output_directory, format)
                .unwrap_or_else(|error| panic!("MKV to {format} should work: {error}"));
        assert!(fs::metadata(&output_path).unwrap().len() > 0);
        assert_ffmpeg_can_decode(&ffmpeg, &output_path);
    }
}
