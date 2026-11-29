# Third-party notices

MultiTool uses third-party libraries and tools. Their licenses remain applicable to their respective components.

- Tauri and its plugins: Apache-2.0 and MIT, as applicable.
- React, Vite, TypeScript, and related JavaScript packages: see each package's license metadata.
- Rust crates: see each crate's license metadata and the generated Cargo dependency tree.
- FFmpeg: Windows releases bundle FFmpeg `n9.1-7-gb19b76de55`, built with GPL-enabled codecs, from the [FFmpeg-Builds autobuild release](https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/tag/autobuild-2026-11-29-12-41). The downloaded archive is verified against SHA-256 `46b093e55b410f03e94479fe810a377a123be5339aa55bd61cf3ba9158972183`. The archive's `LICENSE.txt` is included in the installed and portable Windows packages as `resources/FFmpeg-LICENSE.txt`. FFmpeg source is available from [the corresponding FFmpeg commit](https://github.com/FFmpeg/FFmpeg/commit/b19b76de55); build scripts are available in [FFmpeg-Builds](https://github.com/FFmpeg-Builds/FFmpeg-Builds). Linux Debian packages depend on the distribution's FFmpeg package; Linux AppImages use a system FFmpeg installation.
- LibreOffice: distributed and licensed separately; MultiTool does not bundle it.

This file is a starting point, not a substitute for checking licenses of the exact release artifacts.
