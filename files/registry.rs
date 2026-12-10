//! Windows registry read helpers for Autodesk Flowdesign 2024.

pub const APP_KEY: &str = "Software\\Autodesk\\Autodesk Flowdesign 2024";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Autodesk Flowdesign 2024";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Autodesk Flowdesign 2024") },
        RegValue { name: "Version",     value: String::from("v3.9.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Autodesk Flowdesign 2024") },
        RegValue { name: "Publisher",       value: String::from("Autodesk") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Autodesk Flowdesign 2024\\uninstall.exe\"") },
    ]
}
