//! Windows registry read helpers for Apowersoft Screenshot Pro.

pub const APP_KEY: &str = "Software\\Apowersoft\\Apowersoft Screenshot Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Apowersoft Screenshot Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Apowersoft Screenshot Pro") },
        RegValue { name: "Version",     value: String::from("v2.0.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Apowersoft Screenshot Pro") },
        RegValue { name: "Publisher",       value: String::from("Apowersoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Apowersoft Screenshot Pro\\uninstall.exe\"") },
    ]
}
