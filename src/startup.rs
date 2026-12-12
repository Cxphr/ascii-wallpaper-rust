use std::{io, os::windows::ffi::OsStrExt, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
    System::Registry::*,
};

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const APP_NAME: &str = "AsciiWallpaperRust";

pub fn enabled() -> bool {
    let subkey: Vec<_> = RUN_KEY.encode_utf16().chain(Some(0)).collect();
    let name: Vec<_> = APP_NAME.encode_utf16().chain(Some(0)).collect();
    let mut size = 0;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut size,
        ) == ERROR_SUCCESS
    }
}

pub fn set(enabled: bool, scene: &str) -> Result<(), String> {
    let subkey: Vec<_> = RUN_KEY.encode_utf16().chain(Some(0)).collect();
    let name: Vec<_> = APP_NAME.encode_utf16().chain(Some(0)).collect();
    let result = if enabled {
        let exe = std::env::current_exe().map_err(|err| err.to_string())?;
        let mut command = vec![b'"' as u16];
        command.extend(exe.as_os_str().encode_wide());
        command.extend(format!("\" --background --scene {scene}").encode_utf16());
        if command.len() > 260 {
            return Err(
                "Move the player to a shorter folder path to enable Windows startup.".into(),
            );
        }
        command.push(0);
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                command.as_ptr().cast(),
                (command.len() * 2) as u32,
            )
        }
    } else {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, subkey.as_ptr(), name.as_ptr()) }
    };
    if result == ERROR_SUCCESS || (!enabled && result == ERROR_FILE_NOT_FOUND) {
        Ok(())
    } else {
        Err(format!(
            "Windows startup could not be updated. {}",
            io::Error::from_raw_os_error(result as i32)
        ))
    }
}
