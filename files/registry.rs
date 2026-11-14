//! Windows registry read helpers for Topaz Video Ai 5.

pub const APP_KEY: &str = "Software\\Topaz\\Topaz Video Ai 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Topaz Video Ai 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Topaz Video Ai 5") },
        RegValue { name: "Version",     value: String::from("v2.8.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Topaz Video Ai 5") },
        RegValue { name: "Publisher",       value: String::from("Topaz") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Topaz Video Ai 5\\uninstall.exe\"") },
    ]
}
