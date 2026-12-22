//! Windows registry read helpers for Lavague.

pub const APP_KEY: &str = "Software\\Lavague\\Lavague";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lavague";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lavague") },
        RegValue { name: "Version",     value: String::from("v2.6.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lavague") },
        RegValue { name: "Publisher",       value: String::from("Lavague") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lavague\\uninstall.exe\"") },
    ]
}
