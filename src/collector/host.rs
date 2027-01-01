use serde::Serialize;
use sysinfo::{Product, System};

#[derive(Debug, Serialize)]
pub struct Host {
    pub os: Option<String>,
    pub prod: Option<String>,
    pub uuid: Option<String>,
}

pub fn host_info() -> Host {
    Host {
        os: System::long_os_version().ok(),
        prod: Product::name().ok(),
        uuid: Product::uuid().ok(),
    }
}
