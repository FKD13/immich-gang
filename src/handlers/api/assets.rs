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
    Router::new()
        .route("/{asset_id}/thumbnail", get(thumbnail))
        .route("/{asset_id}/original", get(original))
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
                let bytes = reply.bytes().await.unwrap();
                let slice = bytes.iter().as_slice();

                if !(infer::is_image(slice) || infer::is_video(slice)) {
                    debug!("{:?}", infer::get(slice));
                    return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
                }

                let mut headers = HeaderMap::new();

                headers.insert("Cache-Control", HeaderValue::from_static("max-age=60"));
                headers.insert(
                    "Content-Type",
                    HeaderValue::from_str(infer::get(slice).unwrap().mime_type()).unwrap(),
                );

                Ok((StatusCode::OK, headers, bytes))
            } else {
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn original(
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
                    "{}api/assets/{}/original",
                    state.instance.url, asset.immich_id,
                ))
                .query(&[("apiKey", &state.instance.api_key)])
                .send()
                .await
                .unwrap();

            if reply.status() == StatusCode::OK {
                let bytes = reply.bytes().await.unwrap();
                let slice = bytes.iter().as_slice();

                if !(infer::is_image(slice) || infer::is_video(slice)) {
                    debug!("{:?}", infer::get(slice));
                    return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
                }

                let mut headers = HeaderMap::new();

                headers.insert("Cache-Control", HeaderValue::from_static("max-age=60"));
                headers.insert(
                    "Content-Type",
                    HeaderValue::from_str(infer::get(slice).unwrap().mime_type()).unwrap(),
                );

                Ok((StatusCode::OK, headers, bytes))
            } else {
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
        None => Err(StatusCode::NOT_FOUND),
    }
}
