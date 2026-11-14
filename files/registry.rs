//! Windows registry read helpers for Ecamm Live.

pub const APP_KEY: &str = "Software\\Ecamm\\Ecamm Live";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ecamm Live";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ecamm Live") },
        RegValue { name: "Version",     value: String::from("v2.5.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ecamm Live") },
        RegValue { name: "Publisher",       value: String::from("Ecamm") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ecamm Live\\uninstall.exe\"") },
    ]
}
