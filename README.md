<div align="center">

# RustRecycle

**A lightweight, modern Windows Recycle Bin interface written in Rust.**

[![Release](https://img.shields.io/github/v/release/roxas458/RustRecycle)](https://github.com/roxas458/RustRecycle/releases)
[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-blue)
![Rust](https://img.shields.io/badge/language-Rust-orange)

[Download](https://github.com/roxas458/RustRecycle/releases) · [Report an issue](https://github.com/roxas458/RustRecycle/issues)

</div>

## Overview

RustRecycle provides a clean, modern interface for the actual Windows Recycle Bin. It uses native Windows Shell APIs rather than maintaining a separate trash directory. Designed for responsive startup, low background activity and simple everyday use.

## Features

- Browse, restore and permanently delete recycled files.
- Empty the system Recycle Bin with confirmation.
- Search, filter and sort items by name, size, type and deletion date.
- File icons, image previews and original location details.
- Native Shell change notifications with manual and periodic refresh options.
- Light and dark themes, English and Russian localization.
- Virtualized file list and bounded image caches.
- Installer and portable editions.

## Latest release — 0.1.1

Released December 27, 2026. The refreshed Windows x64 packages were built in [build #7](https://github.com/roxas458/RustRecycle/actions/runs/52127483348). This update improves Shell notifications, restore conflict checks, native resource cleanup, sorting, preview handling and refresh after restore conflicts. The build and automated tests passed, and the project owner reported successful manual testing. A subsequent source audit identified a Recycle Bin statistics ABI regression; the correction in main requires a new build before distribution. See the [release notes](https://github.com/roxas458/RustRecycle/releases/tag/v0.1.1) and [changelog](CHANGELOG.md).

## Download and installation

Visit [GitHub Releases](https://github.com/roxas458/RustRecycle/releases) for Windows x64 packages.

| Edition | File |
| --- | --- |
| Installer | [RustRecycle-0.1.1-Setup-x64.exe](https://github.com/roxas458/RustRecycle/releases/download/v0.1.1/RustRecycle-0.1.1-Setup-x64.exe) |
| Portable | [RustRecycle-0.1.1-Portable-x64.zip](https://github.com/roxas458/RustRecycle/releases/download/v0.1.1/RustRecycle-0.1.1-Portable-x64.zip) |

Run the installer, or extract the portable archive and launch the executable. RustRecycle works with the existing system Recycle Bin; it does not replace the Windows Shell itself.

## System requirements

- Windows 10 or Windows 11 (x64).
- No separate Rust installation required for packaged binaries.

## Build from source

Install stable Rust with the MSVC toolchain and Visual Studio C++ Build Tools, then run:

```powershell
git clone https://github.com/roxas458/RustRecycle.git
cd RustRecycle
cargo build --release --target x86_64-pc-windows-msvc
cargo test --target x86_64-pc-windows-msvc
```

The executable is generated under `target/x86_64-pc-windows-msvc/release/`. GitHub Actions builds and packages Windows distributions on manual dispatch.

## Technology

Rust · egui / eframe · Windows Shell API · Win32 · Inno Setup

## Performance and validation

RustRecycle uses lazy resource loading, bounded caches and event-driven refresh to reduce unnecessary work. Actual memory consumption and startup times depend on the system and Recycle Bin contents. See [runtime validation](docs/runtime-validation.md) for the Windows test checklist.

See [CHANGELOG](CHANGELOG.md) for version history.

## Contributing

Bug reports, suggestions and pull requests are welcome. When reporting an issue, include your Windows version and steps to reproduce it. Use disposable files when testing permanent deletion.

## License

Released under the [MIT License](LICENSE).
