use tokio_postgres::{Client, Config, NoTls};

pub async fn db_connect(username: &str) -> anyhow::Result<Client> {
    let mut config = Config::new();
    config
        .dbname("immich-gang")
        .user("immich-gang")
        .password("immich-gang")
        .host("127.0.0.1")
        .port(5432);
    let (client, conn) = config.connect(NoTls).await?;

    tokio::spawn(async move {
        if let Err(e) = conn.await {
            eprintln!("connection error: {}", e);
        }
    });

    Ok(client)
}
