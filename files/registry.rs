//! Windows registry read helpers for Everything Voidtools 1 5.

pub const APP_KEY: &str = "Software\\Everything\\Everything Voidtools 1 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Everything Voidtools 1 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Everything Voidtools 1 5") },
        RegValue { name: "Version",     value: String::from("v2.5.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Everything Voidtools 1 5") },
        RegValue { name: "Publisher",       value: String::from("Everything") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Everything Voidtools 1 5\\uninstall.exe\"") },
    ]
}
