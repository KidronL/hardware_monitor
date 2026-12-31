use tokio::sync;

#[tokio::main]
async fn main() {
    hardware_monitor::run();
}