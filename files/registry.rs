//! Windows registry read helpers for Superslicer.

pub const APP_KEY: &str = "Software\\Superslicer\\Superslicer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Superslicer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Superslicer") },
        RegValue { name: "Version",     value: String::from("v4.8.13") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Superslicer") },
        RegValue { name: "Publisher",       value: String::from("Superslicer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Superslicer\\uninstall.exe\"") },
    ]
}
