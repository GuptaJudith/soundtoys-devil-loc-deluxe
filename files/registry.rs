//! Windows registry read helpers for Soundtoys Devil Loc Deluxe.

pub const APP_KEY: &str = "Software\\Soundtoys\\Soundtoys Devil Loc Deluxe";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundtoys Devil Loc Deluxe";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundtoys Devil Loc Deluxe") },
        RegValue { name: "Version",     value: String::from("v3.3.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundtoys Devil Loc Deluxe") },
        RegValue { name: "Publisher",       value: String::from("Soundtoys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundtoys Devil Loc Deluxe\\uninstall.exe\"") },
    ]
}
