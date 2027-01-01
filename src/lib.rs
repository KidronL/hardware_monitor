use collector::MonitorSample;
use sysinfo::Users;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::collector::host_info;
use crate::collector::user_info;

mod collector;

pub async fn run() {
    let (tx, mut rx) = mpsc::channel::<MonitorSample>(32);
    let usr = Users::new_with_refreshed_list().expect("Failed to initialize user list");
    let shutdown_token = CancellationToken::new();
    tokio::spawn(shutdown_on_signal(shutdown_token.clone()));
    let handle = tokio::spawn(collector::collect(tx, shutdown_token));

    let usr = user_info(&usr);
    let host = host_info();
    println!("{:#?}\n", usr);
    println!("{:?}\n", host);

    while let Some(info) = rx.recv().await {
        match serde_json::to_string(&info) {
            Ok(json) => {
                println!("{json}\n")
            }
            Err(e) => eprintln!("Failied to serialize {e}"),
        }
    }

    handle.await.expect("collector task panicked");
}

async fn shutdown_on_signal(shutdown_token: CancellationToken) {
    let mut term = signal(SignalKind::terminate()).expect("Unable to listen for sginal");

    tokio::select! {
        _ = term.recv() => {}
        _ = tokio::signal::ctrl_c() => {println!{"Shutting down..."}}
    }

    shutdown_token.cancel();
}
