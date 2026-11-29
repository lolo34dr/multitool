# Third-party notices

MultiTool uses third-party libraries and tools. Their licenses remain applicable to their respective components.

- Tauri and its plugins: Apache-2.0 and MIT, as applicable.
- React, Vite, TypeScript, and related JavaScript packages: see each package's license metadata.
- Rust crates: see each crate's license metadata and the generated Cargo dependency tree.
- FFmpeg: the Windows release workflow bundles the Chocolatey package build. Its LGPL/GPL licensing depends on that build's enabled codecs. Release maintainers must publish the exact FFmpeg build source and notices required by that build before distribution. Linux Debian packages depend on the distribution's FFmpeg package; Linux AppImages use a system FFmpeg installation.
- LibreOffice: distributed and licensed separately; MultiTool does not bundle it.

This file is a starting point, not a substitute for checking licenses of the exact release artifacts.
