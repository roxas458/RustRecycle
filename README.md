# RustRecycle

Native Windows Recycle Bin interface in Rust. MIT license.

## 0.1.0 — Native Windows Integration & Release Preparation

Development snapshot. Native Shell enumeration, item operations, thumbnails, icons, search, chronological sorting, settings and conflict warning with access to the standard Windows Recycle Bin. Conflicts are blocked by preflight; native rename/replace is not implemented.

Installer definition (Inno Setup 6) and portable packaging script are included. Installation is per-user and desktop shortcut is optional. The standard Windows Recycle Bin remains unchanged. System context menu registration and replacement of its desktop icon are pending. Localization is partial.

## Manual Windows x64 build

Install stable Rust, MSVC C++ tools and Windows SDK.

    cargo build --release --target x86_64-pc-windows-msvc
    cargo test --target x86_64-pc-windows-msvc

After successful build, run scripts/PackagePortable.ps1 for the ZIP or compile installer/RustRecycle.iss using Inno Setup 6.

No build, installer compilation or runtime test has been performed. Test restore and deletion with disposable files in a VM first.
