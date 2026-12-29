//! Per-user startup registration and per-session instance guard.

use std::{
    io,
    os::windows::ffi::OsStrExt,
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        System::{Registry::*, Threading::CreateMutexW},
    },
    w,
};

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain([0]).collect()
}

fn status(result: u32) -> io::Result<()> {
    if result == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(result as i32))
    }
}

struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            RegCloseKey(self.0);
        }
    }
}

pub(crate) struct Startup {
    key: Vec<u16>,
    command: Vec<u16>,
}

impl Startup {
    pub(crate) fn current() -> io::Result<Self> {
        Self::new(RUN, &std::env::current_exe()?)
    }

    fn new(key: &str, exe: &Path) -> io::Result<Self> {
        let command: Vec<u16> = std::iter::once(b'"' as u16)
            .chain(exe.as_os_str().encode_wide())
            .chain([b'"' as u16, 0])
            .collect();
        if command.len() > 261 || command[..command.len() - 1].contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Windows Run commands must fit 260 UTF-16 characters.",
            ));
        }
        Ok(Self {
            key: wide(key),
            command,
        })
    }

    fn registration(&self) -> io::Result<Option<Vec<u16>>> {
        unsafe {
            let mut data = vec![0u16; 32768];
            let mut bytes = (data.len() * 2) as u32;
            let result = RegGetValueW(
                HKEY_CURRENT_USER,
                self.key.as_ptr(),
                w!("TaskbarCat"),
                RRF_RT_REG_SZ | RRF_SUBKEY_WOW6464KEY,
                null_mut(),
                data.as_mut_ptr().cast(),
                &mut bytes,
            );
            if result == ERROR_FILE_NOT_FOUND {
                return Ok(None);
            }
            status(result)?;
            data.truncate(bytes as usize / 2);
            Ok(Some(data))
        }
    }

    pub(crate) fn enabled(&self) -> io::Result<bool> {
        Ok(self.registration()?.is_some())
    }

    pub(crate) fn set_enabled(&self, enabled: bool) -> io::Result<()> {
        unsafe {
            let mut handle = null_mut();
            status(RegCreateKeyExW(
                HKEY_CURRENT_USER,
                self.key.as_ptr(),
                0,
                null(),
                REG_OPTION_NON_VOLATILE,
                KEY_QUERY_VALUE | KEY_SET_VALUE | KEY_WOW64_64KEY,
                null(),
                &mut handle,
                null_mut(),
            ))?;
            let key = Key(handle);
            if enabled {
                status(RegSetValueExW(
                    key.0,
                    w!("TaskbarCat"),
                    0,
                    REG_SZ,
                    self.command.as_ptr().cast(),
                    (self.command.len() * 2) as u32,
                ))
            } else {
                let result = RegDeleteValueW(key.0, w!("TaskbarCat"));
                if result == ERROR_FILE_NOT_FOUND {
                    Ok(())
                } else {
                    status(result)
                }
            }
        }
    }
}

pub(crate) struct Instance(HANDLE);
impl Instance {
    pub(crate) fn acquire() -> io::Result<Option<Self>> {
        Self::named(w!("Local\\TaskbarCat.Session"))
    }

    fn named(name: *const u16) -> io::Result<Option<Self>> {
        unsafe {
            let handle = CreateMutexW(null(), 0, name);
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            let instance = Self(handle);
            if GetLastError() == ERROR_ALREADY_EXISTS {
                Ok(None)
            } else {
                Ok(Some(instance))
            }
        }
    }
}
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_toggle_persists_quotes_unicode_and_preserves_other_values() {
        let path = format!("Software\\TaskbarCat\\Tests\\{}", std::process::id());
        struct Cleanup(Vec<u16>);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                unsafe {
                    RegDeleteTreeW(HKEY_CURRENT_USER, self.0.as_ptr());
                }
            }
        }
        let _cleanup = Cleanup(wide(&path));
        let startup =
            Startup::new(&path, Path::new("C:\\Test Folder\\Mèo\\taskbar-cat.exe")).unwrap();
        assert!(!startup.enabled().unwrap());
        startup.set_enabled(true).unwrap();
        assert_eq!(
            startup.registration().unwrap().unwrap(),
            wide("\"C:\\Test Folder\\Mèo\\taskbar-cat.exe\"")
        );
        let reopened = Startup::new(&path, Path::new("C:\\New Folder\\taskbar-cat.exe")).unwrap();
        assert!(reopened.enabled().unwrap());
        unsafe {
            let mut h = null_mut();
            status(RegOpenKeyExW(
                HKEY_CURRENT_USER,
                wide(&path).as_ptr(),
                0,
                KEY_SET_VALUE | KEY_WOW64_64KEY,
                &mut h,
            ))
            .unwrap();
            let key = Key(h);
            let value = wide("untouched");
            status(RegSetValueExW(
                key.0,
                w!("OtherApp"),
                0,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            ))
            .unwrap();
        }
        reopened.set_enabled(true).unwrap();
        assert_eq!(
            reopened.registration().unwrap().unwrap(),
            wide("\"C:\\New Folder\\taskbar-cat.exe\"")
        );
        reopened.set_enabled(false).unwrap();
        reopened.set_enabled(false).unwrap();
        assert!(!startup.enabled().unwrap());
        unsafe {
            let mut bytes = 0;
            status(RegGetValueW(
                HKEY_CURRENT_USER,
                wide(&path).as_ptr(),
                w!("OtherApp"),
                RRF_RT_REG_SZ | RRF_SUBKEY_WOW6464KEY,
                null_mut(),
                null_mut(),
                &mut bytes,
            ))
            .unwrap();
            assert!(bytes > 0);
        }
    }

    #[test]
    fn only_one_instance_can_hold_a_session_name() {
        let name = wide(&format!("Local\\TaskbarCat.Test.{}", std::process::id()));
        let first = Instance::named(name.as_ptr()).unwrap().unwrap();
        assert!(Instance::named(name.as_ptr()).unwrap().is_none());
        drop(first);
        assert!(Instance::named(name.as_ptr()).unwrap().is_some());
    }

    #[test]
    fn mutex_contends_across_processes() {
        const ENV: &str = "TASKBAR_CAT_TEST_MUTEX";
        if let Ok(name) = std::env::var(ENV) {
            assert!(Instance::named(wide(&name).as_ptr()).unwrap().is_none());
            return;
        }
        let name = format!("Local\\TaskbarCat.ProcessTest.{}", std::process::id());
        let _holder = Instance::named(wide(&name).as_ptr()).unwrap().unwrap();
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "startup::tests::mutex_contends_across_processes",
                "--nocapture",
            ])
            .env(ENV, name)
            .status()
            .unwrap();
        assert!(child.success());
    }
}
