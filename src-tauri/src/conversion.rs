use std::env;
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use flate2::write::GzEncoder;
use flate2::Compression;
use image::{ImageFormat, ImageReader};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::image_conversion::save_ico;

const IMAGE_INPUTS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "bmp", "gif", "tif", "tiff", "ico",
];
const VIDEO_INPUTS: &[&str] = &[
    "mp4", "mov", "mkv", "webm", "avi", "m4v", "3gp", "mpeg", "mpg",
];
const AUDIO_INPUTS: &[&str] = &[
    "mp3", "wav", "flac", "aac", "ogg", "opus", "m4a", "wma", "aiff",
];
const DOCUMENT_INPUTS: &[&str] = &[
    "pdf", "doc", "docx", "odt", "rtf", "txt", "html", "htm", "ppt", "pptx", "xls", "xlsx",
];
const MAX_ARCHIVE_ENTRIES: usize = 100_000;
const MAX_ARCHIVE_BYTES: u64 = 10 * 1024 * 1024 * 1024;
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatOption {
    value: String,
    label: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
    file_name: String,
    file_path: String,
    extension: String,
    category: String,
    size_bytes: u64,
    formats: Vec<FormatOption>,
    converter_available: bool,
    capability_message: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversionResult {
    output_path: String,
    bytes_written: u64,
    output_format: String,
}

#[tauri::command]
pub fn inspect_file(app: AppHandle, input_path: String) -> Result<FileInfo, String> {
    let path = PathBuf::from(&input_path);
    let metadata = fs::metadata(&path)
        .map_err(|error| format!("Could not read the selected file: {error}"))?;
    if !metadata.is_file() {
        return Err("Choose a file rather than a folder.".to_string());
    }

    let file_name = path
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or("Selected file")
        .to_string();
    let extension = normalized_extension(&path);
    let (category, formats, capability_message) = formats_for_file(&app, &extension);
    let converter_available = !formats.is_empty();

    Ok(FileInfo {
        file_name,
        file_path: path.to_string_lossy().into_owned(),
        extension,
        category: category.to_string(),
        size_bytes: metadata.len(),
        formats,
        converter_available,
        capability_message,
    })
}

#[tauri::command]
pub async fn convert_file(
    app: AppHandle,
    input_path: String,
    output_directory: String,
    output_format: String,
) -> Result<ConversionResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        convert_file_blocking(
            &app,
            Path::new(&input_path),
            Path::new(&output_directory),
            &output_format,
        )
    })
    .await
    .map_err(|error| format!("The conversion task could not complete: {error}"))?
}

fn formats_for_file(
    app: &AppHandle,
    extension: &str,
) -> (&'static str, Vec<FormatOption>, Option<String>) {
    let ffmpeg_available = if VIDEO_INPUTS.contains(&extension) || AUDIO_INPUTS.contains(&extension)
    {
        ffmpeg_path(app).is_some()
    } else {
        false
    };
    let libreoffice_available = if DOCUMENT_INPUTS.contains(&extension) {
        libreoffice_path().is_some()
    } else {
        false
    };
    formats_for_file_with_capabilities(extension, ffmpeg_available, libreoffice_available)
}

fn formats_for_file_with_capabilities(
    extension: &str,
    ffmpeg_available: bool,
    libreoffice_available: bool,
) -> (&'static str, Vec<FormatOption>, Option<String>) {
    if extension == "zip" {
        return (
            "archive",
            vec![format_option("extract", "Extract to folder")],
            None,
        );
    }
    if extension == "tar.gz" || extension == "tgz" {
        return (
            "archive",
            vec![format_option("extract", "Extract to folder")],
            None,
        );
    }

    let mut formats = if IMAGE_INPUTS.contains(&extension) {
        let current = canonical_image_extension(extension);
        image_output_formats()
            .into_iter()
            .filter(|format| format.value != current)
            .collect()
    } else if VIDEO_INPUTS.contains(&extension) {
        if ffmpeg_available {
            media_video_output_formats()
        } else {
            Vec::new()
        }
    } else if AUDIO_INPUTS.contains(&extension) {
        if ffmpeg_available {
            media_audio_output_formats()
                .into_iter()
                .filter(|format| format.value != extension)
                .collect()
        } else {
            Vec::new()
        }
    } else if DOCUMENT_INPUTS.contains(&extension) {
        if libreoffice_available {
            document_output_formats()
                .into_iter()
                .filter(|format| {
                    format.value != extension && !(extension == "htm" && format.value == "html")
                })
                .collect()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    let category = if IMAGE_INPUTS.contains(&extension) {
        "image"
    } else if VIDEO_INPUTS.contains(&extension) || AUDIO_INPUTS.contains(&extension) {
        "video"
    } else if DOCUMENT_INPUTS.contains(&extension) {
        "document"
    } else {
        "other"
    };

    let capability_message = if VIDEO_INPUTS.contains(&extension)
        || AUDIO_INPUTS.contains(&extension)
    {
        if !ffmpeg_available {
            Some("Audio and video conversions require FFmpeg 4.4 or newer. A release build includes it; local development can use a system installation.".to_string())
        } else {
            None
        }
    } else if DOCUMENT_INPUTS.contains(&extension) && !libreoffice_available {
        Some("Office document conversion requires LibreOffice. Install it to enable document formats; ZIP archiving is available without it.".to_string())
    } else if category == "other" {
        Some("No direct converter is available for this extension yet. You can still package the file as a ZIP archive.".to_string())
    } else {
        None
    };

    formats.push(format_option("zip", "ZIP archive"));
    formats.push(format_option("tar.gz", "TAR.GZ archive"));
    (category, formats, capability_message)
}

#[cfg(test)]
#[path = "conversion_tests.rs"]
mod tests;

fn image_output_formats() -> Vec<FormatOption> {
    vec![
        format_option("png", "PNG"),
        format_option("jpg", "JPEG"),
        format_option("webp", "WebP"),
        format_option("gif", "GIF"),
        format_option("bmp", "BMP"),
        format_option("tiff", "TIFF"),
        format_option("ico", "ICO"),
    ]
}

fn media_video_output_formats() -> Vec<FormatOption> {
    vec![
        format_option("mp4", "MP4 video"),
        format_option("webm", "WebM video"),
        format_option("mkv", "MKV video"),
        format_option("mov", "MOV video"),
        format_option("avi", "AVI video"),
        format_option("mp3", "MP3 audio"),
        format_option("wav", "WAV audio"),
        format_option("flac", "FLAC audio"),
        format_option("gif", "Animated GIF"),
    ]
}

fn media_audio_output_formats() -> Vec<FormatOption> {
    vec![
        format_option("mp3", "MP3"),
        format_option("wav", "WAV"),
        format_option("flac", "FLAC"),
        format_option("ogg", "OGG"),
        format_option("opus", "Opus"),
        format_option("aac", "AAC"),
        format_option("m4a", "M4A"),
    ]
}

fn document_output_formats() -> Vec<FormatOption> {
    vec![
        format_option("pdf", "PDF"),
        format_option("docx", "DOCX"),
        format_option("odt", "ODT"),
        format_option("rtf", "RTF"),
        format_option("txt", "Plain text"),
        format_option("html", "HTML"),
    ]
}

fn format_option(value: &str, label: &str) -> FormatOption {
    FormatOption {
        value: value.to_string(),
        label: label.to_string(),
    }
}

fn normalized_extension(path: &Path) -> String {
    let filename = path
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or_default()
        .to_ascii_lowercase();
    if filename.ends_with(".tar.gz") {
        return "tar.gz".to_string();
    }
    path.extension()
        .and_then(OsStr::to_str)
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn canonical_image_extension(extension: &str) -> &str {
    if extension == "jpeg" {
        "jpg"
    } else if extension == "tif" {
        "tiff"
    } else {
        extension
    }
}

fn convert_file_blocking(
    app: &AppHandle,
    input_path: &Path,
    output_directory: &Path,
    output_format: &str,
) -> Result<ConversionResult, String> {
    let input_metadata = fs::metadata(input_path)
        .map_err(|error| format!("Could not read the selected file: {error}"))?;
    if !input_metadata.is_file() {
        return Err("Choose a file rather than a folder.".to_string());
    }
    if !output_directory.is_dir() {
        return Err("Choose an existing destination folder.".to_string());
    }

    let extension = normalized_extension(input_path);
    let (_, allowed_formats, _) = formats_for_file(app, &extension);
    if !allowed_formats
        .iter()
        .any(|format| format.value == output_format)
    {
        return Err("That output format is not available for this file.".to_string());
    }

    let output_path = match output_format {
        "extract" => extract_archive(input_path, output_directory)?,
        "zip" => create_zip(input_path, output_directory)?,
        "tar.gz" => create_tar_gz(input_path, output_directory)?,
        format
            if image_output_formats()
                .iter()
                .any(|option| option.value == format)
                && IMAGE_INPUTS.contains(&extension.as_str()) =>
        {
            convert_image(input_path, output_directory, format)?
        }
        format
            if DOCUMENT_INPUTS.contains(&extension.as_str())
                && document_output_formats()
                    .iter()
                    .any(|option| option.value == format) =>
        {
            convert_document(input_path, output_directory, format)?
        }
        format
            if (VIDEO_INPUTS.contains(&extension.as_str())
                || AUDIO_INPUTS.contains(&extension.as_str()))
                && (media_video_output_formats()
                    .iter()
                    .any(|option| option.value == format)
                    || media_audio_output_formats()
                        .iter()
                        .any(|option| option.value == format)) =>
        {
            convert_media(app, input_path, output_directory, format)?
        }
        _ => return Err("This conversion is not supported for the selected file.".to_string()),
    };

    let bytes_written = if output_path.is_dir() {
        directory_size(&output_path).unwrap_or(0)
    } else {
        fs::metadata(&output_path)
            .map(|metadata| metadata.len())
            .unwrap_or(0)
    };
    let display_format = if output_format == "extract" {
        "folder"
    } else {
        output_format
    };

    Ok(ConversionResult {
        output_path: output_path.to_string_lossy().into_owned(),
        bytes_written,
        output_format: display_format.to_string(),
    })
}

fn convert_image(
    input_path: &Path,
    output_directory: &Path,
    output_format: &str,
) -> Result<PathBuf, String> {
    let format = image_format(output_format)
        .ok_or_else(|| "The requested image format is not supported.".to_string())?;
    let input = ImageReader::open(input_path)
        .map_err(|error| format!("Could not open the image: {error}"))?
        .with_guessed_format()
        .map_err(|error| format!("Could not detect the image format: {error}"))?;
    let image = input
        .decode()
        .map_err(|error| format!("Could not decode the image: {error}"))?;
    let output_path = unique_file_path(output_directory, input_path, output_format);
    let save_result = if format == ImageFormat::Ico {
        save_ico(&image, &output_path)
    } else if format == ImageFormat::Jpeg {
        image
            .to_rgb8()
            .save_with_format(&output_path, format)
            .map_err(|error| format!("Could not write the converted image: {error}"))
    } else {
        image
            .save_with_format(&output_path, format)
            .map_err(|error| format!("Could not write the converted image: {error}"))
    };
    if let Err(error) = save_result {
        let _ = fs::remove_file(&output_path);
        return Err(error);
    }
    Ok(output_path)
}

fn image_format(extension: &str) -> Option<ImageFormat> {
    match extension {
        "png" => Some(ImageFormat::Png),
        "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
        "webp" => Some(ImageFormat::WebP),
        "gif" => Some(ImageFormat::Gif),
        "bmp" => Some(ImageFormat::Bmp),
        "tiff" | "tif" => Some(ImageFormat::Tiff),
        "ico" => Some(ImageFormat::Ico),
        _ => None,
    }
}

fn convert_media(
    app: &AppHandle,
    input_path: &Path,
    output_directory: &Path,
    output_format: &str,
) -> Result<PathBuf, String> {
    let ffmpeg = ffmpeg_path(app).ok_or_else(|| {
        "FFmpeg could not be found. Install FFmpeg 4.4 or newer, then try again.".to_string()
    })?;
    convert_media_with_ffmpeg(&ffmpeg, input_path, output_directory, output_format)
}

fn convert_media_with_ffmpeg(
    ffmpeg: &Path,
    input_path: &Path,
    output_directory: &Path,
    output_format: &str,
) -> Result<PathBuf, String> {
    let output_path = unique_file_path(output_directory, input_path, output_format);
    let mut command = Command::new(ffmpeg);
    command
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-nostdin")
        .arg("-y")
        .arg("-i")
        .arg(input_path)
        .arg("-map_metadata")
        .arg("0");

    match output_format {
        "mp4" | "mov" => {
            command.args([
                "-c:v", "libx264", "-preset", "medium", "-crf", "23", "-c:a", "aac", "-b:a", "192k",
            ]);
            command.args(["-movflags", "+faststart"]);
        }
        "webm" => {
            command.args([
                "-c:v",
                "libvpx-vp9",
                "-crf",
                "30",
                "-b:v",
                "0",
                "-c:a",
                "libopus",
            ]);
        }
        "mkv" | "avi" => {
            command.arg("-c:v").arg("libx264").arg("-c:a").arg("aac");
        }
        "gif" => {
            command.args(["-vf", "fps=15,scale=960:-1:flags=lanczos", "-loop", "0"]);
        }
        "mp3" => {
            command.args(["-vn", "-c:a", "libmp3lame", "-q:a", "2"]);
        }
        "wav" => {
            command.args(["-vn", "-c:a", "pcm_s16le"]);
        }
        "flac" => {
            command.args(["-vn", "-c:a", "flac"]);
        }
        "ogg" => {
            command.args(["-vn", "-c:a", "libvorbis", "-q:a", "5"]);
        }
        "opus" => {
            command.args(["-vn", "-c:a", "libopus", "-b:a", "128k"]);
        }
        "aac" | "m4a" => {
            command.args(["-vn", "-c:a", "aac", "-b:a", "192k"]);
        }
        _ => {}
    }

    let output = command
        .arg(&output_path)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|error| format!("Could not start FFmpeg: {error}"))?;
    if !output.status.success() {
        let details = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let _ = fs::remove_file(&output_path);
        return Err(if details.is_empty() {
            "FFmpeg could not convert this file with the selected output format.".to_string()
        } else {
            format!("FFmpeg could not convert this file: {details}")
        });
    }
    Ok(output_path)
}

fn convert_document(
    input_path: &Path,
    output_directory: &Path,
    output_format: &str,
) -> Result<PathBuf, String> {
    let soffice = libreoffice_path().ok_or_else(|| {
        "LibreOffice could not be found. Install it to convert office documents.".to_string()
    })?;
    let staging_directory =
        create_unique_directory(output_directory, ".multitool-document-conversion")?;
    let output_name = output_file_name(input_path, output_format);
    let expected_output = staging_directory.join(&output_name);
    let result = Command::new(soffice)
        .arg("--headless")
        .arg("--convert-to")
        .arg(output_format)
        .arg("--outdir")
        .arg(&staging_directory)
        .arg(input_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|error| format!("Could not start LibreOffice: {error}"));

    let output = match result {
        Ok(output) => output,
        Err(error) => {
            let _ = fs::remove_dir_all(&staging_directory);
            return Err(error);
        }
    };
    if !output.status.success() || !expected_output.is_file() {
        let details = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let _ = fs::remove_dir_all(&staging_directory);
        return Err(if details.is_empty() {
            "LibreOffice could not convert this document to the selected format.".to_string()
        } else {
            format!("LibreOffice could not convert this document: {details}")
        });
    }

    let final_path = unique_file_path(output_directory, input_path, output_format);
    if let Err(error) = fs::rename(&expected_output, &final_path) {
        let _ = fs::remove_dir_all(&staging_directory);
        return Err(format!("Could not save the converted document: {error}"));
    }
    let _ = fs::remove_dir_all(&staging_directory);
    Ok(final_path)
}

fn create_zip(input_path: &Path, output_directory: &Path) -> Result<PathBuf, String> {
    let output_path = unique_file_path(output_directory, input_path, "zip");
    let output_file = File::create(&output_path)
        .map_err(|error| format!("Could not create the ZIP archive: {error}"))?;
    let mut archive = ZipWriter::new(output_file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let entry_name = input_path
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or("file");
    archive
        .start_file(entry_name, options)
        .map_err(|error| format!("Could not add the file to the ZIP archive: {error}"))?;
    let mut source = File::open(input_path)
        .map_err(|error| format!("Could not open the selected file: {error}"))?;
    io::copy(&mut source, &mut archive)
        .map_err(|error| format!("Could not write the ZIP archive: {error}"))?;
    archive
        .finish()
        .map_err(|error| format!("Could not finish the ZIP archive: {error}"))?;
    Ok(output_path)
}

fn create_tar_gz(input_path: &Path, output_directory: &Path) -> Result<PathBuf, String> {
    let output_path = unique_file_path(output_directory, input_path, "tar.gz");
    let output_file = File::create(&output_path)
        .map_err(|error| format!("Could not create the TAR.GZ archive: {error}"))?;
    let encoder = GzEncoder::new(output_file, Compression::default());
    let mut archive = tar::Builder::new(encoder);
    let entry_name = input_path.file_name().unwrap_or_else(|| OsStr::new("file"));
    archive
        .append_path_with_name(input_path, entry_name)
        .map_err(|error| format!("Could not add the file to the TAR.GZ archive: {error}"))?;
    let encoder = archive
        .into_inner()
        .map_err(|error| format!("Could not finish the TAR archive: {error}"))?;
    encoder
        .finish()
        .map_err(|error| format!("Could not finish the compressed archive: {error}"))?;
    Ok(output_path)
}

fn extract_archive(input_path: &Path, output_directory: &Path) -> Result<PathBuf, String> {
    let extracted_directory = unique_extraction_directory(output_directory, input_path);
    fs::create_dir(&extracted_directory)
        .map_err(|error| format!("Could not create the extraction folder: {error}"))?;
    let result = if normalized_extension(input_path) == "zip" {
        extract_zip(input_path, &extracted_directory)
    } else {
        extract_tar_gz(input_path, &extracted_directory)
    };
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&extracted_directory);
        return Err(error);
    }
    Ok(extracted_directory)
}

fn extract_zip(input_path: &Path, destination: &Path) -> Result<(), String> {
    let file = File::open(input_path)
        .map_err(|error| format!("Could not open the ZIP archive: {error}"))?;
    let mut archive =
        ZipArchive::new(file).map_err(|error| format!("This ZIP archive is invalid: {error}"))?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err("This archive contains too many files to extract safely.".to_string());
    }
    let mut total_bytes = 0_u64;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("Could not read a ZIP entry: {error}"))?;
        total_bytes = total_bytes.saturating_add(entry.size());
        if total_bytes > MAX_ARCHIVE_BYTES {
            return Err("This archive expands beyond the 10 GB extraction limit.".to_string());
        }
        let relative_path = entry
            .enclosed_name()
            .ok_or_else(|| {
                "This archive contains a path that escapes the extraction folder.".to_string()
            })?
            .to_path_buf();
        let output_path = destination.join(relative_path);
        if entry.is_dir() {
            fs::create_dir_all(&output_path)
                .map_err(|error| format!("Could not create an extracted folder: {error}"))?;
            continue;
        }
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create an extracted folder: {error}"))?;
        }
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&output_path)
            .map_err(|error| format!("Could not create an extracted file: {error}"))?;
        io::copy(&mut entry, &mut output)
            .map_err(|error| format!("Could not write an extracted file: {error}"))?;
    }
    Ok(())
}

fn extract_tar_gz(input_path: &Path, destination: &Path) -> Result<(), String> {
    let file = File::open(input_path)
        .map_err(|error| format!("Could not open the TAR.GZ archive: {error}"))?;
    let decoder = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(decoder);
    let entries = archive
        .entries()
        .map_err(|error| format!("This TAR.GZ archive is invalid: {error}"))?;
    let mut count = 0_usize;
    let mut total_bytes = 0_u64;
    for entry in entries {
        count += 1;
        if count > MAX_ARCHIVE_ENTRIES {
            return Err("This archive contains too many files to extract safely.".to_string());
        }
        let mut entry = entry.map_err(|error| format!("Could not read a TAR entry: {error}"))?;
        let entry_type = entry.header().entry_type();
        if !entry_type.is_file() && !entry_type.is_dir() {
            return Err(
                "This archive contains links or special files, which MultiTool will not extract."
                    .to_string(),
            );
        }
        let relative_path = entry
            .path()
            .map_err(|error| format!("Could not read a TAR path: {error}"))?
            .into_owned();
        let relative_path = normalized_safe_tar_path(&relative_path).ok_or_else(|| {
            "This archive contains a path that escapes the extraction folder.".to_string()
        })?;
        total_bytes = total_bytes.saturating_add(entry.size());
        if total_bytes > MAX_ARCHIVE_BYTES {
            return Err("This archive expands beyond the 10 GB extraction limit.".to_string());
        }
        let output_path = destination.join(relative_path);
        if entry_type.is_dir() {
            fs::create_dir_all(&output_path)
                .map_err(|error| format!("Could not create an extracted folder: {error}"))?;
            continue;
        }
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create an extracted folder: {error}"))?;
        }
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&output_path)
            .map_err(|error| format!("Could not create an extracted file: {error}"))?;
        io::copy(&mut entry, &mut output)
            .map_err(|error| format!("Could not write an extracted file: {error}"))?;
    }
    Ok(())
}

fn normalized_safe_tar_path(path: &Path) -> Option<PathBuf> {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!normalized.as_os_str().is_empty()).then_some(normalized)
}

fn unique_file_path(output_directory: &Path, input_path: &Path, extension: &str) -> PathBuf {
    let stem = input_path
        .file_stem()
        .and_then(OsStr::to_str)
        .unwrap_or("converted-file");
    let base = format!("{stem}-converted");
    let suffix = if extension == "tar.gz" {
        "tar.gz"
    } else {
        extension
    };
    for index in 1..10_000 {
        let name = if index == 1 {
            format!("{base}.{suffix}")
        } else {
            format!("{base}-{index}.{suffix}")
        };
        let candidate = output_directory.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    output_directory.join(format!("{base}-{}.{}", std::process::id(), suffix))
}

fn unique_extraction_directory(output_directory: &Path, input_path: &Path) -> PathBuf {
    let filename = input_path
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or("archive");
    let base = filename
        .strip_suffix(".tar.gz")
        .or_else(|| filename.strip_suffix(".tgz"))
        .or_else(|| filename.strip_suffix(".zip"))
        .unwrap_or(filename);
    for index in 1..10_000 {
        let name = if index == 1 {
            format!("{base}-extracted")
        } else {
            format!("{base}-extracted-{index}")
        };
        let candidate = output_directory.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    output_directory.join(format!("archive-extracted-{}", std::process::id()))
}

fn output_file_name(input_path: &Path, extension: &str) -> String {
    let stem = input_path
        .file_stem()
        .and_then(OsStr::to_str)
        .unwrap_or("converted-file");
    format!("{stem}.{extension}")
}

fn create_unique_directory(parent: &Path, prefix: &str) -> Result<PathBuf, String> {
    for index in 1..10_000 {
        let candidate = parent.join(format!("{prefix}-{}-{index}", std::process::id()));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!(
                    "Could not create a temporary conversion folder: {error}"
                ))
            }
        }
    }
    Err("Could not find a free temporary conversion folder.".to_string())
}

fn ffmpeg_path(app: &AppHandle) -> Option<PathBuf> {
    if let Some(override_path) = env::var_os("MULTITOOL_FFMPEG_PATH") {
        let path = PathBuf::from(override_path);
        if path.is_file() {
            return Some(path);
        }
    }
    let filename = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    if let Ok(resource_dir) = app.path().resource_dir() {
        for candidate in [
            resource_dir.join(filename),
            resource_dir.join("resources").join(filename),
        ] {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if let Ok(executable) = env::current_exe() {
        if let Some(parent) = executable.parent() {
            for candidate in [
                parent.join(filename),
                parent.join("resources").join(filename),
            ] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    find_program(filename).or_else(|| find_program("ffmpeg"))
}

fn libreoffice_path() -> Option<PathBuf> {
    find_program(if cfg!(windows) {
        "soffice.exe"
    } else {
        "soffice"
    })
    .or_else(|| {
        find_program(if cfg!(windows) {
            "libreoffice.exe"
        } else {
            "libreoffice"
        })
    })
}

fn find_program(name: &str) -> Option<PathBuf> {
    let candidate = Path::new(name);
    if candidate.components().count() > 1 && candidate.is_file() {
        return Some(candidate.to_path_buf());
    }
    env::var_os("PATH")?
        .to_string_lossy()
        .split(if cfg!(windows) { ';' } else { ':' })
        .find_map(|directory| {
            let path = Path::new(directory).join(name);
            path.is_file().then_some(path)
        })
}

fn directory_size(path: &Path) -> io::Result<u64> {
    let mut total = 0_u64;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let metadata = entry.metadata()?;
        if metadata.is_dir() {
            total = total.saturating_add(directory_size(&entry.path())?);
        } else {
            total = total.saturating_add(metadata.len());
        }
    }
    Ok(total)
}
