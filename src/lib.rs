use std::sync::Arc;

use anyhow::Result;
use askama::Template;
use axum::Router;
use cornucopia::queries::instances::Instance;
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
    instance: Arc<Instance>,
}

pub async fn run_server(
    client: Client,
    host: Option<&str>,
    port: Option<u16>,
) -> anyhow::Result<()> {
    let instance = load_instance(&client).await?;

    let state = AppState {
        client: Arc::new(client),
        instance: Arc::new(instance),
    };

    let app = Router::new()
        .nest("/gangs/", handlers::gangs::routes())
        .nest("/neighbors/", handlers::neighbors::routes())
        .with_state(state);

    let listener =
        tokio::net::TcpListener::bind((host.unwrap_or("0.0.0.0"), port.unwrap_or(8080))).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn load_instance(client: &Client) -> Result<Instance> {
    let url: url::Url = creonf::required_parse("GANG_IMMICH_URL")?;
    let api_key: String = creonf::required("GANG_IMMICH_API_KEY")?;

    let instance = cornucopia::queries::instances::r#where()
        .bind(client, &None, &Some(&url.as_str()), &Some(&api_key))
        .opt()
        .await?;

    Ok(instance.unwrap_or(
        cornucopia::queries::instances::insert()
            .bind(client, &url.as_str(), &api_key)
            .one()
            .await?,
    ))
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
