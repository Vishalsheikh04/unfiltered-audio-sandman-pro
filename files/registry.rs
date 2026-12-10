//! Windows registry read helpers for Unfiltered Audio Sandman Pro.

pub const APP_KEY: &str = "Software\\Unfiltered\\Unfiltered Audio Sandman Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Unfiltered Audio Sandman Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Unfiltered Audio Sandman Pro") },
        RegValue { name: "Version",     value: String::from("v2.5.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Unfiltered Audio Sandman Pro") },
        RegValue { name: "Publisher",       value: String::from("Unfiltered") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Unfiltered Audio Sandman Pro\\uninstall.exe\"") },
    ]
}
