use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    info!("tincctl-rs starting up (skeleton)");
    // TODO: initialize config, core, transport, device, api, etc.
}
