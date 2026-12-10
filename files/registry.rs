//! Windows registry read helpers for Dassault Abaqus Explicit 2024.

pub const APP_KEY: &str = "Software\\Dassault\\Dassault Abaqus Explicit 2024";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dassault Abaqus Explicit 2024";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dassault Abaqus Explicit 2024") },
        RegValue { name: "Version",     value: String::from("v1.7.3") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dassault Abaqus Explicit 2024") },
        RegValue { name: "Publisher",       value: String::from("Dassault") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dassault Abaqus Explicit 2024\\uninstall.exe\"") },
    ]
}
