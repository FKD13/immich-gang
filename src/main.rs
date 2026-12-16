use immich_gang::{db_connect, run_server};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Hello, world!");

    let client = db_connect(
        "immich-gang",
        "immich-gang",
        "immich-gang",
        "127.0.0.1",
        5432,
    )
    .await?;

    run_server(client, Some("127.0.0.1"), Some(8080)).await?;

    Ok(())
}
