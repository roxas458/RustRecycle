# RustRecycle

Native Windows Recycle Bin interface in Rust. MIT license.

## 0.1.0 — Final Core Integration & Pre-Release Stabilization

Development snapshot. Adds optional per-user desktop background context menu registration with removal, duplicate destination preflight, HRESULT reporting, x64 query structure alignment and refresh/keyboard refinements. Standard Recycle Bin remains unchanged. Conflict resolution delegates to Windows; native rename/replace and full localization remain pending.

## Manual Windows x64 build

Install stable Rust, MSVC tools and Windows SDK.

    cargo build --release --target x86_64-pc-windows-msvc
    cargo test --target x86_64-pc-windows-msvc

After building, run scripts/PackagePortable.ps1 or compile installer/RustRecycle.iss with Inno Setup 6. Optional desktop menu: run scripts/DesktopMenu.ps1 -Executable with the full executable path; use -Remove to undo. On Windows 11 the entry may appear under Show more options.

No build or runtime tests were run. Verify all native operations using disposable files in a Windows VM. No performance measurements are available.
