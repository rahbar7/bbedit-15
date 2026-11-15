//! Windows registry read helpers for Bbedit 15.

pub const APP_KEY: &str = "Software\\Bbedit\\Bbedit 15";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bbedit 15";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bbedit 15") },
        RegValue { name: "Version",     value: String::from("v2.0.20") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bbedit 15") },
        RegValue { name: "Publisher",       value: String::from("Bbedit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bbedit 15\\uninstall.exe\"") },
    ]
}
