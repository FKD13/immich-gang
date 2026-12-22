use std::{sync::Arc, time::Duration};

use anyhow::Result;
use askama::Template;
use axum::Router;
use cornucopia::queries::instances::Instance;
use refinery::Report;
use serde::{Deserialize, Serialize};
use tokio::time::sleep;
use tokio_postgres::{Client, Config, NoTls};
use uuid::Uuid;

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

async fn background(state: AppState) {
    loop {
        match background_job(&state).await {
            Ok(()) => println!("background job: ok"),
            Err(e) => println!("background job: error({:?})", e),
        };
        sleep(Duration::from_mins(5)).await;
    }
}

async fn background_job(state: &AppState) -> Result<()> {
    let client = reqwest::Client::new();

    #[derive(Serialize, Deserialize, Debug)]
    struct ServerAbout {
        pub version: String,
        pub licensed: bool,
    }

    let data: ServerAbout = client
        .get(format!("{}api/server/about", state.instance.url))
        .query(&[("apiKey", &state.instance.api_key)])
        .send()
        .await?
        .json()
        .await?;

    println!("{:?}", data);

    #[derive(Serialize, Deserialize, Debug)]
    #[serde(rename_all = "camelCase")]
    struct Album {
        pub id: Uuid,
        pub album_name: String,
    }

    let albums: Vec<Album> = client
        .get(format!("{}api/albums", state.instance.url))
        .query(&[("apiKey", &state.instance.api_key)])
        .send()
        .await?
        .json()
        .await?;

    for album in albums {
        println!("{:?}", &album);
        let _ = cornucopia::queries::albums::insert()
            .bind(
                state.client.as_ref(),
                &state.instance.id,
                &album.id,
                &album.album_name,
            )
            .one()
            .await;

        #[derive(Serialize, Deserialize, Debug)]
        #[serde(rename_all = "camelCase")]
        struct TimeBucketS {
            pub time_bucket: String,
            pub count: i64,
        }

        let buckets: Vec<TimeBucketS> = client
            .get(format!("{}api/timeline/buckets", state.instance.url))
            .query(&[
                ("apiKey", &state.instance.api_key),
                ("albumId", &album.id.into()),
            ])
            .send()
            .await?
            .json()
            .await?;

        println!("{:?}", buckets);

        for bucket in buckets {
            #[derive(Serialize, Deserialize, Debug)]
            #[serde(rename_all = "camelCase")]
            struct TimeBucket {
                pub id: Vec<uuid::Uuid>,
            }

            let bucket: TimeBucket = client
                .get(format!("{}api/timeline/bucket", state.instance.url))
                .query(&[
                    ("apiKey", &state.instance.api_key),
                    ("timeBucket", &bucket.time_bucket),
                ])
                .send()
                .await?
                .json()
                .await?;

            println!("{:?}", bucket);
        }
    }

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
    };

    tokio::task::spawn(background(state.clone()));

    let app = Router::new()
        .nest("/albums/", handlers::albums::routes())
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
