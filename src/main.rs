use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::System;

//TODO: (1)Clean up main, (2)break out logic into seperate files, (3)add functionality for system health
struct HardwareInfo {
    seq: u64,
    ts: u64,
    cpu_percentage: f32,
    mem_used: u64,
    mem_total: u64,
}

fn main() {
    let (tx, rx) = mpsc::channel::<HardwareInfo>();
    let running = Arc::new(AtomicBool::new(true));
    let flag = Arc::clone(&running);

    let handle = thread::spawn(move || {
        let mut sys = System::new().expect("Failed to initialize");
        sys.refresh_cpu_usage();
        let mut seq = 0;

        while flag.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_secs(5));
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

            if tx.send(hardware_info).is_err() {
                break; // receiver is gone
            }
        }
    });

    for info in rx {
        println!(
            "seq={} ts={} cpu={:.1}% mem={}/{}",
            info.seq, info.ts, info.cpu_percentage, info.mem_used, info.mem_total
        );
    }

    handle.join().expect("collector thread panicked");
}