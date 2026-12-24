use immich_gang::{db_connect, logging, run_server};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    logging::init();

    println!("Hello, world!");

    let host = creonf::optional("GANG_HOST")?.unwrap_or("127.0.0.1".into());
    let port = creonf::optional_parse("GANG_PORT")?.unwrap_or(8080);

    let client = db_connect(
        "immich-gang",
        "immich-gang",
        "immich-gang",
        "127.0.0.1",
        5432,
    )
    .await?;

    run_server(client, Some(&host), Some(port)).await?;

    Ok(())
}
