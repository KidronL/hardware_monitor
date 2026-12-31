#[tokio::main]
async fn main() {
    hardware_monitor::run().await;
}
