//! Windows registry read helpers for Dmg Audio Trackcomp.

pub const APP_KEY: &str = "Software\\Dmg\\Dmg Audio Trackcomp";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dmg Audio Trackcomp";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dmg Audio Trackcomp") },
        RegValue { name: "Version",     value: String::from("v4.7.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dmg Audio Trackcomp") },
        RegValue { name: "Publisher",       value: String::from("Dmg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dmg Audio Trackcomp\\uninstall.exe\"") },
    ]
}
