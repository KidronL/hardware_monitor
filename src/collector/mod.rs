use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::{System, Disks};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use serde::Serialize;


mod disks;
mod host;
mod performance;
mod user;

pub use host::host_info;
pub use user::user_info;

use disks::{DiskInfo, disk_info};
use performance::{Performance, performance_metrics};

#[derive(Debug, Serialize)]
pub struct MonitorSample {
    pub agent_id: u64,
    pub seq: u64,
    pub ts: u64,
    pub performance: Performance,
    pub disks: Vec<DiskInfo>,
}

pub async fn collect(tx: mpsc::Sender<MonitorSample>, shutdown_token: CancellationToken) {
    let mut sys = System::new().expect("Failed to initialize system monitor");
    let mut dsk = Disks::new_with_refreshed_list().expect("Failed to initialize disk monitor");

    sys.refresh_cpu_usage();
    let mut seq = 0;

    loop {
        tokio::select! {
            _ = shutdown_token.cancelled() => break,
            _ = tokio::time::sleep(Duration::from_secs(5)) => {}
        }

        dsk.refresh(true);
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