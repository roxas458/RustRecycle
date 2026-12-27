use windows::{
    core::{Interface, PWSTR},
    Win32::{System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED},
    UI::Shell::{SHGetKnownFolderItem, FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT,
        IShellItem, IShellItem2, IEnumShellItems, BHID_EnumItems, SIGDN_NORMALDISPLAY,
        SIGDN_DESKTOPABSOLUTEPARSING, IContextMenu, BHID_SFUIObject, CMINVOKECOMMANDINFO},
    System::Com::CoTaskMemFree},
};
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub original: String,
    pub kind: String,
    pub deleted: String,
    pub deleted_ticks: Option<u64>,
    pub size: String,
    pub bytes: Option<u64>,
}
pub(crate) struct Apartment;
impl Apartment {
    pub(crate) fn new() -> windows::core::Result<Self> {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?; }
        Ok(Self)
    }
}
impl Drop for Apartment { fn drop(&mut self) { unsafe { CoUninitialize(); } } }

unsafe fn take_string(p: PWSTR) -> String {
    let s = unsafe { p.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(p.0.cast())); }
    s
}
pub(crate) fn display(item: &IShellItem, kind: windows::Win32::UI::Shell::SIGDN) -> windows::core::Result<String> {
    unsafe { Ok(take_string(item.GetDisplayName(kind)?)) }
}
fn property(item: &IShellItem2, name: &str) -> Option<String> {
    use windows::Win32::UI::Shell::PropertiesSystem::{PSGetPropertyKeyFromName, PSFormatForDisplayAlloc, PDFF_DEFAULT};
    use windows::core::HSTRING;
    unsafe {
        let mut key = Default::default();
        PSGetPropertyKeyFromName(&HSTRING::from(name), &mut key).ok()?;
        let value = item.GetProperty(&key).ok()?;
        let p = PSFormatForDisplayAlloc(&key, &value, PDFF_DEFAULT).ok()?;
        Some(take_string(p))
    }
}
pub(crate) fn visit(mut f: impl FnMut(IShellItem) -> windows::core::Result<()>) -> windows::core::Result<()> {
    visit_until(|item| { f(item)?; Ok(false) })
}
pub(crate) fn visit_until(mut f: impl FnMut(IShellItem) -> windows::core::Result<bool>) -> windows::core::Result<()> {
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None)?;
        let iter: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut slot: [Option<IShellItem>; 16] = Default::default();
            let mut count = 0;
            iter.Next(&mut slot, Some(&mut count))?;
            if count == 0 { break; }
            for item in slot.into_iter().take(count as usize).flatten() { if f(item)? { return Ok(()); } }
        }
    }
    Ok(())
}
fn file_name(display_name: String) -> String {
    std::path::Path::new(&display_name).file_name()
        .map(|name| name.to_string_lossy().into_owned()).unwrap_or(display_name)
}
pub fn list() -> Result<Vec<Item>, String> {
    let result = (|| -> windows::core::Result<Vec<Item>> {
        let _apartment = Apartment::new()?;
        let mut items = Vec::new();
        use windows::Win32::UI::Shell::PropertiesSystem::{PSGetPropertyKeyFromName, PSFormatForDisplayAlloc, PDFF_DEFAULT};
        let key = |name: &str| {
            let mut k = Default::default();
            unsafe { PSGetPropertyKeyFromName(&windows::core::HSTRING::from(name), &mut k).ok()?; }
            Some(k)
        };
        let original_key = key("System.Recycle.DeletedFrom");
        let kind_key = key("System.ItemTypeText");
        let date_key = key("System.Recycle.DateDeleted");
        let size_key = key("System.Size");
        visit(|item| {
            let id = display(&item, SIGDN_DESKTOPABSOLUTEPARSING)?;
            let name = file_name(display(&item, SIGDN_NORMALDISPLAY)?);
            let item2: IShellItem2 = item.cast()?;
            let n = size_key.as_ref().and_then(|k| unsafe { item2.GetUInt64(k).ok() });
            let formatted = |key: &Option<_>| -> Option<String> {
                let k = key.as_ref()?;
                unsafe {
                    let value = item2.GetProperty(k).ok()?;
                    Some(take_string(PSFormatForDisplayAlloc(k, &value, PDFF_DEFAULT).ok()?))
                }
            };
            let ticks = date_key.as_ref().and_then(|k| unsafe { item2.GetFileTime(k).ok() }).map(|ft| (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime));
            items.push(Item { id, name, original: formatted(&original_key).unwrap_or_default(),
                kind: formatted(&kind_key).unwrap_or_default(),
                deleted: formatted(&date_key).unwrap_or_default(),
                deleted_ticks: ticks,
                size: n.map(crate::model::format_size).unwrap_or_default(), bytes: n });
            Ok(())
        })?;
        Ok(items)
    })();
    result.map_err(|e| format!("0x{:08X}: {}", e.code().0 as u32, e))
}
pub fn operate(ids: HashSet<String>, restore: bool) -> Result<(), String> {
    if ids.is_empty() { return Ok(()); }
    let result = (|| -> windows::core::Result<()> {
        let _apartment = Apartment::new()?;
        let mut found = Vec::new();
        visit_until(|item| {
            if ids.contains(&display(&item, SIGDN_DESKTOPABSOLUTEPARSING)?) { found.push(item); }
            Ok(found.len() == ids.len())
        })?;
        if found.len() != ids.len() { return Err(windows::core::Error::from_hresult(windows::core::HRESULT(0x80070490u32 as i32))); }
        // Conservative preflight: do not overwrite existing destinations.
        if restore {
            let mut destinations = HashSet::new();
            for item in &found {
                let item2: IShellItem2 = item.cast()?;
                let parent = property(&item2, "System.Recycle.DeletedFrom").unwrap_or_default();
                let name = file_name(display(item, SIGDN_NORMALDISPLAY)?);
                let destination = std::path::Path::new(&parent).join(name);
                if parent.is_empty() || !destinations.insert(destination.to_string_lossy().to_lowercase()) || destination.try_exists().unwrap_or(true) {
                    return Err(windows::core::Error::from_hresult(windows::core::HRESULT(0x80070050u32 as i32)));
                }
            }
        }
        for item in found {
            if restore {
                let item2: IShellItem2 = item.cast()?;
                let parent = property(&item2, "System.Recycle.DeletedFrom").unwrap_or_default();
                let name = file_name(display(&item, SIGDN_NORMALDISPLAY)?);
                if parent.is_empty() || name.is_empty() || std::path::Path::new(&parent).join(name).try_exists().unwrap_or(true) {
                    return Err(windows::core::Error::from_hresult(windows::core::HRESULT(0x80070050u32 as i32)));
                }
            }
            unsafe {
                let menu: IContextMenu = item.BindToHandler(None, &BHID_SFUIObject)?;
                let verb = if restore { b"undelete\0".as_ptr() } else { b"delete\0".as_ptr() };
                let info = CMINVOKECOMMANDINFO {
                    cbSize: std::mem::size_of::<CMINVOKECOMMANDINFO>() as u32,
                    lpVerb: windows::core::PCSTR(verb),
                    nShow: 1,
                    ..Default::default()
                };
                menu.InvokeCommand(&info)?;
            }
        }
        Ok(())
    })();
    result.map_err(|e| format!("0x{:08X}: {}", e.code().0 as u32, e))
}
