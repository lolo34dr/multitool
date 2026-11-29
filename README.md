# MultiTool

MultiTool is a desktop file-conversion workspace built with Tauri and Rust. It is designed to keep common image and archive conversions local, use FFmpeg for audio and video, and optionally use LibreOffice for office documents.

The project is intentionally modular: a format is offered only when the application has a converter for it. “All file types” is not a safe promise for one converter, so unsupported conversions return a clear message instead of producing a broken file.

## Current capabilities

- Convert common raster images between PNG, JPEG, WebP, BMP, GIF, TIFF, and ICO.
- Convert common video and audio formats through FFmpeg when it is installed or bundled with the release.
- Create and extract ZIP and TAR.GZ archives. Archive extraction rejects paths that escape the selected destination.
- Convert office documents through LibreOffice when `soffice` is installed.
- Choose an input file, output format, and destination from the English-language desktop interface.
- Check for signed application updates. Installed Windows builds and Linux AppImages use the Tauri updater; the Windows portable archive displays a release notice and must be replaced manually.

## Development

Requirements:

- Node.js 20 or newer and npm.
- Rust stable and Cargo.
- Tauri 2 platform prerequisites. See the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system.
- FFmpeg 4.4 or newer for audio/video conversion. Windows releases bundle FFmpeg; the Linux Debian package declares it as a dependency. Linux AppImage users need FFmpeg on their system PATH.
- LibreOffice is optional and is required only for office document conversions.

Install JavaScript dependencies and run the desktop app:

```sh
npm ci
npm run tauri dev
```

Create a production build:

```sh
npm run tauri build
```

In the shared cloud workspace, Rust is installed under `/workspace/.cargo` and `/workspace/.rustup`. Initialize that toolchain before running Tauri commands:

```sh
export CARGO_HOME=/workspace/.cargo
export RUSTUP_HOME=/workspace/.rustup
export PATH="$CARGO_HOME/bin:$PATH"
```

## Releases and updates

Releases are created by pushing a version tag such as `v0.1.0`. The tag must match the versions in `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`.

Before the first release:

1. Create a private directory and generate a Tauri updater key pair with `mkdir -p ~/.tauri && npx tauri signer generate --write-keys ~/.tauri/multitool.key`.
2. Replace the placeholder at `plugins.updater.pubkey` in `src-tauri/tauri.conf.json` with the generated public key.
3. Add the private key contents and its password to the GitHub repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Never commit the private key.
4. Push a matching `vX.Y.Z` tag.

The release workflow builds a Windows NSIS installer, a Windows portable ZIP, a Linux AppImage, and a Linux Debian package. Signed updater artifacts are published alongside the release. The Windows installer downloads WebView2 when needed. The portable ZIP expects the WebView2 Evergreen Runtime to already be installed, checks for updates, and links to the new portable archive; replacing a running portable executable safely requires a manual refresh. Installed Windows builds and Linux AppImages can apply signed updates in-app. Debian package updates are managed by the distribution's package manager.

## Format support and limitations

MultiTool uses format-specific converters rather than pretending every file can become every other file. Image conversions use Rust image codecs. Audio and video conversions require FFmpeg. Office document conversion requires LibreOffice. The exact codec and document conversions available depend on the installed or bundled converter build.

## License

This project is licensed under the MIT License. FFmpeg and other third-party components retain their own licenses; see `THIRD_PARTY_NOTICES.md`.
