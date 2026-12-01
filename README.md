<div align="center">
  <img src="src-tauri/icons/app-icon.svg" alt="MultiTool app icon" width="104" height="104">
  <h1>MultiTool</h1>
  <p><strong>Your everyday file tools, all in one place.</strong></p>
  <p>Convert images, audio, video, and documents — or package files into archives — with a fast desktop app that works locally on your computer.</p>
  <p>
    <a href="https://github.com/lolo34dr/multitool/releases/latest">Download MultiTool</a> ·
    <a href="#quick-start">Quick start</a> ·
    <a href="#supported-formats">Supported formats</a> ·
    <a href="https://github.com/lolo34dr/multitool/issues">Report an issue</a>
  </p>
  <p>
    <a href="https://github.com/lolo34dr/multitool/releases/latest"><img src="https://img.shields.io/github/v/release/lolo34dr/multitool?style=flat-square&color=7058e1" alt="Latest release"></a>
    <a href="https://github.com/lolo34dr/multitool/actions/workflows/ci.yml"><img src="https://github.com/lolo34dr/multitool/actions/workflows/ci.yml/badge.svg?branch=main" alt="Build status"></a>
    <a href="LICENSE"><img src="https://img.shields.io/github/license/lolo34dr/multitool?style=flat-square" alt="MIT license"></a>
  </p>
</div>

![Coding Time: not tracked · Lines of Code: 2055 · Lines of Comments: 1 · Repo Size: 259 KiB · Views: GitHub Traffic · Release Downloads: 62](repo-metrics.svg)

[GitHub Traffic](https://github.com/lolo34dr/multitool/graphs/traffic) · [Releases](https://github.com/lolo34dr/multitool/releases)

<sub>Snapshot: 2026-12-01 · Source lines counted with cloc, excluding common dependency and build directories. Downloads count GitHub release assets.</sub>

## Why I made it

Small file tasks often mean hunting for another website, handing it a file, and navigating a pile of ads. MultiTool brings common conversions into one clean desktop workspace. Your files stay on your device; conversion happens locally.

The app is built with [Tauri](https://tauri.app/) and Rust. Image and archive tools use built-in codecs; FFmpeg powers audio and video; LibreOffice enables document conversion when installed.

## Quick start

1. Download the right build from [Releases](https://github.com/lolo34dr/multitool/releases/latest).
   - **Windows:** choose the installer (`.exe`) for a standard setup, or the portable `.zip` to run from a folder.
   - **Linux:** choose the AppImage or Debian package (`.deb`).
2. Open MultiTool and select a file.
3. Choose one of the available output formats and where to save it, then convert.

MultiTool only offers formats it can convert from the selected file. Image and archive conversions work out of the box. Audio/video conversion needs FFmpeg, and document conversion needs LibreOffice; see [Requirements](#requirements).

## Supported formats

| Tool | Input formats | Available outputs | Extra requirement |
| --- | --- | --- | --- |
| **Images** | PNG, JPG/JPEG, WebP, BMP, GIF, TIF/TIFF, ICO | PNG, JPEG, WebP, GIF, BMP, TIFF, ICO | None |
| **Video** | MP4, MOV, MKV, WebM, AVI, M4V, 3GP, MPEG, MPG | MP4, WebM, MKV, MOV, AVI, MP3, WAV, FLAC, animated GIF | FFmpeg 4.4+ |
| **Audio** | MP3, WAV, FLAC, AAC, OGG, Opus, M4A, WMA, AIFF | MP3, WAV, FLAC, OGG, Opus, AAC, M4A | FFmpeg 4.4+ |
| **Documents** | PDF, DOC, DOCX, ODT, RTF, TXT, HTML, HTM, PPT, PPTX, XLS, XLSX | PDF, DOCX, ODT, RTF, TXT, HTML | LibreOffice |
| **Archives** | Any regular file; ZIP and TAR.GZ/TGZ can be extracted | ZIP, TAR.GZ; extract ZIP and TAR.GZ/TGZ | None |

The source format is hidden from the output list when converting. Available document conversions can vary by source and by the formats supported by your LibreOffice installation. MultiTool does not promise arbitrary conversions between every file type.

Archive extraction blocks entries that try to write outside the folder you selected.

## Requirements

- **FFmpeg 4.4 or newer** for audio and video conversion. Windows releases include FFmpeg. On Linux, install FFmpeg on your system; the Debian package declares it as a dependency.
- **LibreOffice** for document conversions. Install it separately and make sure `soffice` is available on your system PATH.
- **WebView2 Evergreen Runtime** for the Windows portable build. The standard installer can download WebView2 if it is missing.

## Updates and release builds

New releases are published on [GitHub Releases](https://github.com/lolo34dr/multitool/releases/latest). The release workflow creates:

- A Windows installer and a Windows portable ZIP.
- A Linux AppImage and Debian package.
- Signed updater files for supported builds.

The Windows installer and Linux AppImage can install signed updates in the app. The portable Windows build checks for a newer version and links to its download; replace the portable folder manually. Debian package updates go through your package manager.

## Development

### Requirements

- Node.js 20 or newer and npm.
- Rust stable and Cargo.
- The [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system.

### Run locally

```sh
npm ci
npm run tauri dev
```

Build a release bundle with:

```sh
npm run tauri build
```

## Contributing and support

Found a bug or have an idea? [Open an issue](https://github.com/lolo34dr/multitool/issues) with your operating system, the input and output formats, and the steps to reproduce it. Please do not attach private files.

## License

MultiTool is licensed under the [MIT License](LICENSE). FFmpeg and other third-party components retain their own licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
