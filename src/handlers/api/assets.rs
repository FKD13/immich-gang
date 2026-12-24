use askama::Template;
use axum::{
    Router,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    routing::get,
};
use cornucopia::queries::{self, assets::Asset};
use tracing::debug;
use uuid::Uuid;

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/{asset_id}/thumbnail", get(thumbnail))
}

#[derive(Template)]
#[template(path = "assets/index.html")]
struct Index<'a> {
    assets: &'a Vec<Asset>,
}

async fn thumbnail(
    state: State<AppState>,
    Path(asset_id): Path<Uuid>,
) -> Result<(StatusCode, HeaderMap, Bytes), StatusCode> {
    let opt_asset = queries::assets::where_id()
        .bind(state.client.as_ref(), &asset_id)
        .opt()
        .await
        .unwrap();

    debug!("{} {:?}", asset_id, opt_asset);

    match opt_asset {
        Some(asset) => {
            let reply = state
                .web_client
                .get(format!(
                    "{}api/assets/{}/thumbnail",
                    state.instance.url, asset.immich_id,
                ))
                .query(&[("apiKey", &state.instance.api_key)])
                .send()
                .await
                .unwrap();

            if reply.status() == StatusCode::OK {
                let mut headers = HeaderMap::new();
                headers.insert("Cache-Control", HeaderValue::from_static("max-age=60"));

                Ok((StatusCode::OK, headers, reply.bytes().await.unwrap()))
            } else {
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
        None => Err(StatusCode::NOT_FOUND),
    }
}
