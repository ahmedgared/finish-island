// Files from the shelf: open with their app (shell.openPath), show in Explorer
// (shell.showItemInFolder), and drag out to Explorer or another app (webContents.startDrag).
use windows::{
    core::HSTRING,
    Win32::{
        Foundation::HWND,
        System::{Com::IDataObject, Ole::DROPEFFECT_COPY},
        UI::{
            Shell::*,
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
};

pub fn open(p: &str) {
    unsafe {
        ShellExecuteW(None, &HSTRING::from("open"), &HSTRING::from(p), None, None, SW_SHOWNORMAL);
    }
}

pub fn reveal(p: &str) {
    unsafe {
        let mut pidl = std::ptr::null_mut();
        if SHParseDisplayName(&HSTRING::from(p), None, &mut pidl, 0, None).is_ok() && !pidl.is_null() {
            let _ = SHOpenFolderAndSelectItems(pidl, None, 0);
            windows::Win32::System::Com::CoTaskMemFree(Some(pidl as _));
        }
    }
}

/// A shell drag of the file (copy), from the window thread; returns when it's dropped or cancelled.
pub fn drag_out(hwnd: HWND, p: &str) {
    unsafe {
        let data = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(p), None).and_then(|item| item.BindToHandler::<_, IDataObject>(None, &BHID_DataObject));
        if let Ok(data) = data {
            let _ = SHDoDragDrop(Some(hwnd), &data, None, DROPEFFECT_COPY);
        }
    }
}

/// The Open dialog: a folder (`folder`) or a file of the given (name, pattern) kind.
/// (3.3.102) One dialog, several file types. The plugin dialog offered only "*.nvp", a single entry,
/// so a plugin that arrives as a .zip could not even be selected - the user saw one filter and his
/// file greyed out. Every caller passes what it will really accept, and an "All files" entry goes on
/// the end so nothing is ever invisible in the list.
pub fn pick_multi(owner: Option<HWND>, title: &str, folder: bool, filters: &[(&str, &str)]) -> Option<String> {
    pick_with(owner, title, folder, None, filters)
}

pub fn pick(owner: Option<HWND>, title: &str, folder: bool, filter: Option<(&str, &str)>) -> Option<String> {
    pick_with(owner, title, folder, filter, &[])
}

fn pick_with(owner: Option<HWND>, title: &str, folder: bool, filter: Option<(&str, &str)>, more: &[(&str, &str)]) -> Option<String> {
    use windows::Win32::{
        System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
        UI::Shell::{Common::COMDLG_FILTERSPEC, FileOpenDialog, IFileOpenDialog, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH},
    };
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let _ = d.SetTitle(&HSTRING::from(title));
        let mut opts = d.GetOptions().ok()? | FOS_FORCEFILESYSTEM;
        if folder {
            opts |= FOS_PICKFOLDERS;
        } else {
            opts |= FOS_FILEMUSTEXIST;
        }
        let _ = d.SetOptions(opts);
        // every filter the caller listed, then "All files" so nothing is hidden from the list
        let mut all: Vec<(String, String)> = filter.iter().chain(more.iter()).map(|(n, s)| (n.to_string(), s.to_string())).collect();
        if !all.is_empty() {
            all.push(("All files".to_string(), "*.*".to_string()));
        }
        let names: Vec<HSTRING> = all.iter().map(|(n, _)| HSTRING::from(n.as_str())).collect();
        let specs: Vec<HSTRING> = all.iter().map(|(_, s)| HSTRING::from(s.as_str())).collect();
        let f: Vec<COMDLG_FILTERSPEC> = names
            .iter()
            .zip(specs.iter())
            .map(|(n, s)| COMDLG_FILTERSPEC { pszName: windows::core::PCWSTR(n.as_ptr()), pszSpec: windows::core::PCWSTR(s.as_ptr()) })
            .collect();
        if !f.is_empty() {
            let _ = d.SetFileTypes(&f);
        }
        d.Show(owner).ok()?;
        let item = d.GetResult().ok()?;
        let p = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _));
        s
    }
}
