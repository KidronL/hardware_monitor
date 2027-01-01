use serde::Serialize;
use sysinfo::Users;
use std::os::unix::fs::MetadataExt;

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub curr_user: Option<String>,
}

#[cfg(target_os = "macos")]
pub fn user_info(usr: &Users) -> UserInfo {
    let Ok(meta) = std::fs::metadata("/dev/console") else {
        return UserInfo { curr_user: None };
    };

    let uid = meta.uid();

    UserInfo {
        curr_user: usr
            .iter()
            .find(|u| **u.id() == uid)
            .map(|u| u.name().to_string()),
    }
}