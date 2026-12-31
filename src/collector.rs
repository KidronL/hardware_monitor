use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::System;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct HardwareInfo {
    pub id: u64,
    pub seq: u64,
    pub ts: u64,
    pub cpu_percentage: f32,
    pub mem_used: u64,
    pub mem_total: u64,
}

pub async fn collect(tx: mpsc::Sender<HardwareInfo>, shutdown_token: CancellationToken) {

    let mut sys = System::new().expect("Failed to initialize system monitor");
    sys.refresh_cpu_usage();
    let mut seq = 0;

    loop {
        tokio::select! {
            _ = shutdown_token.cancelled() => break,
            _ = tokio::time::sleep(Duration::from_secs(5)) => {}
        }
    

        sys.refresh_cpu_usage();
        sys.refresh_memory();
        seq += 1;

        let hardware_info = HardwareInfo {
            id: 1,
            seq,
            ts: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            cpu_percentage: sys.global_cpu_usage(),
            mem_used: sys.used_memory(),
            mem_total: sys.total_memory(),
            };

        if tx.send(hardware_info).await.is_err() {
            break; // receiver is gone
        }
     }

}