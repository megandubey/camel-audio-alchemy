//! Windows registry read helpers for Camel Audio Alchemy.

pub const APP_KEY: &str = "Software\\Camel\\Camel Audio Alchemy";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Camel Audio Alchemy";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Camel Audio Alchemy") },
        RegValue { name: "Version",     value: String::from("v4.3.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Camel Audio Alchemy") },
        RegValue { name: "Publisher",       value: String::from("Camel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Camel Audio Alchemy\\uninstall.exe\"") },
    ]
}
