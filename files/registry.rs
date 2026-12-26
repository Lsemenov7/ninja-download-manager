//! Windows registry read helpers for Ninja Download Manager.

pub const APP_KEY: &str = "Software\\Ninja\\Ninja Download Manager";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ninja Download Manager";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ninja Download Manager") },
        RegValue { name: "Version",     value: String::from("v3.1.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ninja Download Manager") },
        RegValue { name: "Publisher",       value: String::from("Ninja") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ninja Download Manager\\uninstall.exe\"") },
    ]
}
