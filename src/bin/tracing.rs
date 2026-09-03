use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    traceit().await;
   
    Ok(())
}

async fn traceit() {
    tracing_subscriber::fmt::init();
 info!("Starting the software");
    info!("Adding user");
    info!("Adding user failed");
    info!("Adding user succeded");
}