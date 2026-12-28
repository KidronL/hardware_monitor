use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::System;
use tokio::sync::mpsc;

struct HardwareInfo {
    seq: u64,
    ts: u64,
    cpu_percentage: f32,
    mem_used: u64,
    mem_total: u64,
}
#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<HardwareInfo>(32);
    let running = Arc::new(AtomicBool::new(true));
    let flag = Arc::clone(&running);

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

    while let Some(info) = rx.recv().await {
        println!(
            "seq={} ts={} cpu={:.1}% mem={}/{}",
            info.seq, info.ts, info.cpu_percentage, info.mem_used, info.mem_total
        );
    }

    handle.await.expect("collector task panicked");
}