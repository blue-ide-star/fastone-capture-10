//! Windows registry read helpers for Fastone Capture 10.

pub const APP_KEY: &str = "Software\\Fastone\\Fastone Capture 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fastone Capture 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fastone Capture 10") },
        RegValue { name: "Version",     value: String::from("v2.4.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fastone Capture 10") },
        RegValue { name: "Publisher",       value: String::from("Fastone") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fastone Capture 10\\uninstall.exe\"") },
    ]
}
