//! Native Shell API. No direct manipulation of $Recycle.Bin.
use crate::model::BinStats;
use std::ffi::c_void;
use std::ptr::null;

#[cfg_attr(target_arch = "x86", repr(C, packed(1)))]
#[cfg_attr(not(target_arch = "x86"), repr(C))]
struct QueryInfo {
    size: u32,
    items: i64,
    bytes: i64,
}

#[cfg(test)]
mod tests {
    use super::QueryInfo;

    #[test]
    fn query_info_matches_shell_abi_layout() {
        assert_eq!(std::mem::offset_of!(QueryInfo, size), 0);
        assert_eq!(std::mem::offset_of!(QueryInfo, items), 8);
        assert_eq!(std::mem::offset_of!(QueryInfo, bytes), 16);
        assert_eq!(std::mem::size_of::<QueryInfo>(), 24);
    }
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHQueryRecycleBinW(root: *const u16, info: *mut QueryInfo) -> i32;
    fn SHEmptyRecycleBinW(hwnd: *mut c_void, root: *const u16, flags: u32) -> i32;
    fn ShellExecuteW(hwnd: *mut c_void, operation: *const u16, file: *const u16,
        parameters: *const u16, directory: *const u16, show: i32) -> isize;
}

fn check(hr: i32) -> Result<(), String> {
    if hr < 0 { Err(format!("Windows Shell error: 0x{:08X}", hr as u32)) } else { Ok(()) }
}

pub fn query() -> Result<BinStats, String> {
    let mut info = QueryInfo { size: std::mem::size_of::<QueryInfo>() as u32, bytes: 0, items: 0 };
    check(unsafe { SHQueryRecycleBinW(null(), &mut info) })?;
    Ok(BinStats { bytes: info.bytes.max(0) as u64, items: info.items.max(0) as u64 })
}

pub fn empty() -> Result<(), String> {
    // Keep Windows' own confirmation and progress UI enabled.
    check(unsafe { SHEmptyRecycleBinW(std::ptr::null_mut(), null(), 0) })
}

pub fn open_system_bin() -> Result<(), String> {
    let path: Vec<u16> = "shell:RecycleBinFolder".encode_utf16().chain([0]).collect();
    let result = unsafe { ShellExecuteW(std::ptr::null_mut(), null(), path.as_ptr(), null(), null(), 1) };
    if result <= 32 { Err(format!("Cannot open Recycle Bin: {result}")) } else { Ok(()) }
}
