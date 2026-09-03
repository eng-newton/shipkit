use anyhow::Result;

pub async fn test() -> bool {
    true
}

#[tokio::main]
async fn main() -> Result<()> {
    let result = test().await;

    println!("Result: {result}");

    Ok(())
}