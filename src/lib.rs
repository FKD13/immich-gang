use std::sync::Arc;

use askama::Template;
use axum::{Router, response::Html, routing::get};
use cornucopia::queries::test;
use refinery::Report;
use tokio_postgres::{Client, Config, NoTls};

mod dtos;
mod handlers;

#[derive(Template)]
#[template(path = "test.html")]
struct TestTemplate<'a> {
    name: &'a str,
}

#[derive(Clone)]
struct AppState {
    client: Arc<Client>,
}

pub async fn run_server(
    client: Client,
    host: Option<&str>,
    port: Option<u16>,
) -> anyhow::Result<()> {
    let tests = test::select_test().bind(&client).all().await?;
    dbg!(&tests);

    let state = AppState {
        client: Arc::new(client),
    };

    let app = Router::new()
        .nest("/neighbors/", handlers::neighbors::routes())
        .route(
            "/",
            get(|| async move { Html(TestTemplate { name: &tests[0] }.render().unwrap()) }),
        )
        .with_state(state);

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

    let (mut client, conn) = config.connect(NoTls).await?;

    tokio::spawn(async move {
        if let Err(e) = conn.await {
            eprintln!("connection error: {}", e);
        }
    });

    migrate(&mut client).await?;

    Ok(client)
}

mod embedded {
    use refinery::embed_migrations;
    embed_migrations!("./db/migrations");
}

async fn migrate(client: &mut Client) -> anyhow::Result<Report> {
    Ok(embedded::migrations::runner().run_async(client).await?)
}
