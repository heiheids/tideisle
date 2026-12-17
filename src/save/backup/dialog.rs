//! Win32 公共对话框。宽字符支持中文路径；绑定游戏窗口并禁止改动工作目录。
use std::{ffi::OsString, io, os::windows::ffi::OsStringExt, path::PathBuf};
use windows_sys::Win32::UI::{Controls::Dialogs::*, Input::KeyboardAndMouse::GetActiveWindow};

pub(super) fn pick(export: Option<u64>, en: bool) -> io::Result<Option<PathBuf>> {
    let title = match (export, en) {
        (None, false) => "导入岛屿存档",
        (None, true) => "Import island",
        (Some(_), false) => "导出岛屿存档",
        (Some(_), true) => "Export island",
    };
    let title: Vec<_> = title.encode_utf16().chain([0]).collect();
    let mut path = vec![0_u16; 32768];
    if let Some(id) = export {
        for (dst, ch) in path
            .iter_mut()
            .zip(format!("TideIsle-{id}.zip").encode_utf16())
        {
            *dst = ch;
        }
    }
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        // SAFETY: 仅获取调用线程的活动窗口，允许为空。
        hwndOwner: unsafe { GetActiveWindow() },
        lpstrTitle: title.as_ptr(),
        lpstrFilter: windows_sys::w!("Tide Isle (*.zip)\0*.zip\0"),
        nFilterIndex: 1,
        lpstrDefExt: windows_sys::w!("zip"),
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        Flags: OFN_EXPLORER
            | OFN_HIDEREADONLY
            | OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | OFN_DONTADDTORECENT
            | if export.is_some() {
                OFN_OVERWRITEPROMPT | OFN_NOREADONLYRETURN | OFN_NOTESTFILECREATE
            } else {
                OFN_FILEMUSTEXIST
            },
        ..Default::default()
    };
    // SAFETY: 同步调用；所有指针所引用的缓冲区都保持有效，长度按 UTF-16 单元传递。
    unsafe {
        let ok = if export.is_some() {
            GetSaveFileNameW(&mut dialog)
        } else {
            GetOpenFileNameW(&mut dialog)
        };
        if ok == 0 {
            return if CommDlgExtendedError() == 0 {
                Ok(None)
            } else {
                Err(io::Error::other("file dialog failed"))
            };
        }
    }
    let end = path
        .iter()
        .position(|&c| c == 0)
        .ok_or(io::ErrorKind::InvalidData)?;
    Ok(Some(OsString::from_wide(&path[..end]).into()))
}
