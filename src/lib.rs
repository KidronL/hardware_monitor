use std::sync::atomic::{AtomicBool};
use std::sync::{Arc};
use tokio::sync::mpsc;
use collector::HardwareInfo;
mod collector;

pub async fn run() {
    let (tx, mut rx) = mpsc::channel::<HardwareInfo>(32);
    let running = Arc::new(AtomicBool::new(true));
    let handle = tokio::spawn(collector::collect(tx, running));


    while let Some(info) = rx.recv().await {
        println!(
            "seq={} ts={} cpu={:.1}% mem={}/{}",
            info.seq, info.ts, info.cpu_percentage, info.mem_used, info.mem_total
        );
    }

    handle.await.expect("collector task panicked");

}