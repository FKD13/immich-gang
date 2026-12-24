use std::{sync::Arc, time::Duration};

use anyhow::Result;
use askama::Template;
use axum::Router;
use cornucopia::queries::instances::Instance;
use refinery::Report;
use reqwest::Client as WebClient;
use tokio::time::sleep;
use tokio_postgres::{Client, Config, NoTls};
use tower_http::trace::TraceLayer;
use tracing::{info, warn};

mod dtos;
mod handlers;
mod jobs;
pub mod logging;

#[derive(Template)]
#[template(path = "test.html")]
struct TestTemplate<'a> {
    name: &'a str,
}

#[derive(Clone, Debug)]
struct AppState {
    client: Arc<Client>,
    instance: Arc<Instance>,
    web_client: WebClient,
}

async fn background(state: AppState) {
    loop {
        let now = std::time::Instant::now();
        match background_job(&state).await {
            Ok(()) => info!("background job: ok"),
            Err(e) => warn!("background job: error({:?})", e),
        };
        info!("took: {}s", now.elapsed().as_secs_f64());
        sleep(Duration::from_mins(5)).await;
    }
}

async fn background_job(state: &AppState) -> Result<()> {
    jobs::instances::sync_assets(state.clone()).await?;
    jobs::instances::sync_albums(state.clone()).await?;

    Ok(())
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
        web_client: WebClient::new(),
    };

    tokio::task::spawn(background(state.clone()));

    let app = Router::new()
        .nest("/api/assets/", handlers::api::assets::routes())
        .nest("/albums/", handlers::albums::routes())
        .nest("/assets/", handlers::assets::routes())
        .nest("/gangs/", handlers::gangs::routes())
        .nest("/neighbors/", handlers::neighbors::routes())
        .layer(TraceLayer::new_for_http())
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

    match instance {
        Some(instance) => Ok(instance),
        None => Ok(cornucopia::queries::instances::insert()
            .bind(client, &url.as_str(), &api_key)
            .one()
            .await?),
    }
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
