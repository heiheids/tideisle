//! 在主线程展示系统 ZIP 文件选择器，文件内容仍由共用的存档逻辑校验。
use macroquad::miniquad::native::apple::{
    apple_util::{nsstring_to_string, str_to_nsstring},
    frameworks::{ObjcId, class, msg_send, sel, sel_impl},
};
use std::{io, path::PathBuf};

pub(super) fn pick(export: Option<u64>, en: bool) -> io::Result<Option<PathBuf>> {
    let title = match (export, en) {
        (None, false) => "导入岛屿存档",
        (None, true) => "Import island",
        (Some(_), false) => "导出岛屿存档",
        (Some(_), true) => "Export island",
    };
    // SAFETY: 从游戏主窗口同步调用。离开 AppKit 的自动释放池前复制选中的路径。
    unsafe {
        let panel: ObjcId = if let Some(id) = export {
            let panel: ObjcId = msg_send![class!(NSSavePanel), savePanel];
            let name = str_to_nsstring(&format!("TideIsle-{id}.zip"));
            let () = msg_send![panel, setNameFieldStringValue: name];
            panel
        } else {
            msg_send![class!(NSOpenPanel), openPanel]
        };
        let types: ObjcId = msg_send![class!(NSArray), arrayWithObject: str_to_nsstring("zip")];
        let () = msg_send![panel, setAllowedFileTypes: types];
        let () = msg_send![panel, setTitle: str_to_nsstring(title)];
        let response: isize = msg_send![panel, runModal];
        if response != 1 {
            return Ok(None);
        }
        let url: ObjcId = msg_send![panel, URL];
        if !url.is_null() {
            let path: ObjcId = msg_send![url, path];
            if !path.is_null() {
                return Ok(Some(PathBuf::from(nsstring_to_string(path))));
            }
        }
        Err(io::Error::other("Missing file path"))
    }
}
