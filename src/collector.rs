use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use sysinfo::System;
use tokio::sync::mpsc;

pub struct HardwareInfo {
    pub seq: u64,
    pub ts: u64,
    pub cpu_percentage: f32,
    pub mem_used: u64,
    pub mem_total: u64,
}

pub async fn collect(tx: mpsc::Sender<HardwareInfo>, running: Arc<AtomicBool>) {

    let handle = tokio::spawn(async move {
        let mut sys = System::new().expect("Failed to initialize system monitor");
        sys.refresh_cpu_usage();
        let mut seq = 0;

        while flag.load(Ordering::Relaxed) {
            tokio::time::sleep(Duration::from_secs(5)).await;
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            seq += 1;

            let hardware_info = HardwareInfo {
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
    });

}