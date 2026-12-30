use askama::Template;
use axum::{
    Router,
    extract::{Path, State},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use cornucopia::queries::{
    self,
    albums::{Album, AlbumAssets},
};
use uuid::Uuid;

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/{album_id}/", get(view))
}

#[derive(Template)]
#[template(path = "albums/index.html")]
struct Index<'a> {
    albums: &'a Vec<Album>,
}

#[derive(Template)]
#[template(path = "albums/view.html")]
struct View<'a> {
    album: &'a AlbumAssets,
}

async fn index(state: State<AppState>) -> Html<String> {
    let albums = queries::albums::get()
        .bind(state.client.as_ref())
        .all()
        .await
        .unwrap();

    Html(Index { albums: &albums }.render().unwrap())
}

async fn view(state: State<AppState>, Path(album_id): Path<Uuid>) -> Response {
    let album = queries::albums::where_id_with_assets()
        .bind(state.client.as_ref(), &album_id)
        .one()
        .await
        .unwrap();

    Html(View { album: &album }.render().unwrap()).into_response()
}
