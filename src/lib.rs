use std::sync::atomic::{AtomicBool};
use std::sync::{Arc};
use tokio::sync::mpsc;
use collector::HardwareInfo;
use tokio_util::sync::CancellationToken;
use tokio::signal::unix::{signal, SignalKind};
mod collector;

pub async fn run() {
    let (tx, mut rx) = mpsc::channel::<HardwareInfo>(32);
    let running = Arc::new(AtomicBool::new(true));
    let handle = tokio::spawn(collector::collect(tx, running));
    let token = CancellationToken::new();
    tokio::spawn(close(token.clone()));


    while let Some(info) = rx.recv().await {
        println!(
            "seq={} ts={} cpu={:.1}% mem={}/{}",
            info.seq, info.ts, info.cpu_percentage, info.mem_used, info.mem_total
        );
    }

    handle.await.expect("collector task panicked");

}

pub async fn close(token: CancellationToken) {
    let mut term = signal(SignalKind::terminate()).expect("Unable to listen for sginal");

    tokio::select! {
        _ = term.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }

    token.cancel();
}