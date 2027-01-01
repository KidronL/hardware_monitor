use serde::Serialize;
use std::os::unix::fs::MetadataExt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::{Disks, Product, System, Users};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Serialize)]
pub struct MonitorSample {
    pub agent_id: u64,
    pub seq: u64,
    pub ts: u64,
    pub performance: Performance,
    pub disks: Vec<DiskInfo>,
}

#[derive(Debug, Serialize)]
pub struct Host {
    pub os: String,
    pub prod: String,
    pub uuid: String,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub curr_user: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Performance {
    pub cpu_percentage: f32,
    pub mem_used: u64,
    pub mem_total: u64,
}

#[derive(Debug, Serialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub total: u64,
    pub available: u64,
}

fn performance_metrics(sys: &System) -> Performance {
    Performance {
        cpu_percentage: sys.global_cpu_usage(),
        mem_used: sys.used_memory(),
        mem_total: sys.total_memory(),
    }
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

fn disk_info(dsk: &Disks) -> Vec<DiskInfo> {
    dsk.iter()
        .map(|d| DiskInfo {
            name: d.name().to_string_lossy().into_owned(),
            mount_point: d.mount_point().to_string_lossy().into_owned(),
            total: d.total_space(),
            available: d.available_space(),
        })
        .collect()
}

pub fn host_info() -> Host {
    Host {
        os: System::long_os_version().expect("Could not find OS information"),
        prod: Product::name().expect("Could not find Product name."),
        uuid: Product::uuid().expect("Could not find product uuid"),
    }
}

pub async fn collect(tx: mpsc::Sender<MonitorSample>, shutdown_token: CancellationToken) {
    let mut sys = System::new().expect("Failed to initialize system monitor");
    let mut dsk = Disks::new_with_refreshed_list().expect("Failed to initialize disk monitor");

    sys.refresh_cpu_usage();
    dsk.refresh(true);
    let mut seq = 0;

    loop {
        tokio::select! {
            _ = shutdown_token.cancelled() => break,
            _ = tokio::time::sleep(Duration::from_secs(5)) => {}
        }

        sys.refresh_cpu_usage();
        sys.refresh_memory();
        seq += 1;

        let monitor_sample = MonitorSample {
            agent_id: 1,
            seq,
            ts: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            performance: performance_metrics(&sys),
            disks: disk_info(&dsk),
        };

        if tx.send(monitor_sample).await.is_err() {
            break; // receiver is gone
        }
    }
}
