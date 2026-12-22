use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::sync::mpsc;
use std::thread;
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

    let (tx, rx) = mpsc::channel::<Sample>();

    let handle = thread::spawn(move || {
        let mut sys = System::new();
        sys.refresh_cpu_usage();
        let mut seq = 0;

        while flag.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_secs(5));
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            seq += 1;

            
        }
    })

}