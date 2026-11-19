//! Windows registry read helpers for Heavyocity Mosaic.

pub const APP_KEY: &str = "Software\\Heavyocity\\Heavyocity Mosaic";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Heavyocity Mosaic";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Heavyocity Mosaic") },
        RegValue { name: "Version",     value: String::from("v4.1.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Heavyocity Mosaic") },
        RegValue { name: "Publisher",       value: String::from("Heavyocity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Heavyocity Mosaic\\uninstall.exe\"") },
    ]
}
