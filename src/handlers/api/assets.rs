use askama::Template;
use axum::body::Body;
use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use cornucopia::queries::{self, assets::Asset};
use reqwest::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE};
use tracing::debug;
use uuid::Uuid;

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/{asset_id}/thumbnail", get(thumbnail))
        .route("/{asset_id}/original", get(original))
}

#[derive(Template)]
#[template(path = "assets/index.html")]
struct Index<'a> {
    assets: &'a Vec<Asset>,
}

async fn thumbnail(state: State<AppState>, Path(asset_id): Path<Uuid>) -> Response {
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
                let content_type = reply.headers().get(CONTENT_TYPE).unwrap().clone();
                let content_length = reply.headers().get(CONTENT_LENGTH).unwrap().clone();
                let res_builder = axum::response::Response::builder()
                    .status(StatusCode::OK)
                    .header(CACHE_CONTROL, HeaderValue::from_static("max-age=60"))
                    .header(CONTENT_TYPE, content_type)
                    .header(CONTENT_LENGTH, content_length);

                res_builder
                    .body(Body::from_stream(reply.bytes_stream()))
                    .unwrap()
                    .into_response()
            } else {
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn original(state: State<AppState>, Path(asset_id): Path<Uuid>) -> Response {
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
                    "{}api/assets/{}/original",
                    state.instance.url, asset.immich_id,
                ))
                .query(&[("apiKey", &state.instance.api_key)])
                .send()
                .await
                .unwrap();

            if reply.status() == StatusCode::OK {
                let content_type = reply.headers().get(CONTENT_TYPE).unwrap().clone();
                let content_length = reply.headers().get(CONTENT_LENGTH).unwrap().clone();
                let res_builder = axum::response::Response::builder()
                    .status(StatusCode::OK)
                    .header(CACHE_CONTROL, HeaderValue::from_static("max-age=60"))
                    .header(CONTENT_TYPE, content_type)
                    .header(CONTENT_LENGTH, content_length);

                res_builder
                    .body(Body::from_stream(reply.bytes_stream()))
                    .unwrap()
                    .into_response()
            } else {
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
