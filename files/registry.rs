//! Windows registry read helpers for Spine Professional.

pub const APP_KEY: &str = "Software\\Spine\\Spine Professional";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spine Professional";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spine Professional") },
        RegValue { name: "Version",     value: String::from("v2.1.3") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spine Professional") },
        RegValue { name: "Publisher",       value: String::from("Spine") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spine Professional\\uninstall.exe\"") },
    ]
}
