use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use hardware_query::SystemOverview;

//TODO: (1)Clean up main, (2)break out logic into seperate files, (3)add functionality for system health
struct HardwareInfo {
    seq: u64,
    ts: u64,
    cpu_percentage: f32,
    mem_used: u64,
    mem_total: u64,
}
fn main() {
    let running = Arc::new(AtomicBool::new(true)); //Atomic types enabled shared ownership between threads
    let flag = Arc::clone(&running);

    sys_summ(); 

    // Logic for the heartbeat to return a println statement then sleep before looping again
    let handle = thread::spawn(move || {
        let mut seq: u64 = 0;
        while flag.load(Ordering::Relaxed) {
            seq += 1;
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();

            println!("[hearbeat] seq={seq} ts={now}");

            thread::sleep(Duration::from_secs(5));
        }  
    });

    thread::sleep(Duration::from_secs(30));
    running.store(false, Ordering::Relaxed);

}

//TODO: Format return data of sys_summ.
fn sys_summ() {
    let overview = SystemOverview::quick();

    println!("{:?}", overview);

}