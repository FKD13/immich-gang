use askama::Template;
use axum::{Router, response::Html, routing::get};
use cornucopia::queries::test;
use tokio_postgres::{Client, Config, NoTls};

mod handlers;

#[derive(Template)]
#[template(path = "test.html")]
struct TestTemplate<'a> {
    name: &'a str,
}

pub async fn run_server(
    client: Client,
    host: Option<&str>,
    port: Option<u16>,
) -> anyhow::Result<()> {
    let tests = test::select_test().bind(&client).all().await?;
    dbg!(&tests);

    let app = Router::new()
        .nest("/neighbors/", handlers::neighbors::routes())
        .route(
            "/",
            get(|| async move { Html(TestTemplate { name: &tests[0] }.render().unwrap()) }),
        );

    let listener =
        tokio::net::TcpListener::bind((host.unwrap_or("0.0.0.0"), port.unwrap_or(8080))).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

pub async fn db_connect(
    username: &str,
    password: &str,
    database: &str,
    host: &str,
    port: u16,
) -> anyhow::Result<Client> {
    let mut config = Config::new();
    config.user(username);
    config.password(password);
    config.dbname(database);
    config.host(host);
    config.port(port);

    let (client, conn) = config.connect(NoTls).await?;

    tokio::spawn(async move {
        if let Err(e) = conn.await {
            eprintln!("connection error: {}", e);
        }
    });

    Ok(client)
}
