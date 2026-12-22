//! Windows registry read helpers for Langgraph.

pub const APP_KEY: &str = "Software\\Langgraph\\Langgraph";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Langgraph";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Langgraph") },
        RegValue { name: "Version",     value: String::from("v1.2.27") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Langgraph") },
        RegValue { name: "Publisher",       value: String::from("Langgraph") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Langgraph\\uninstall.exe\"") },
    ]
}
