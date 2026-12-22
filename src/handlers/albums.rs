use askama::Template;
use axum::{Router, extract::State, response::Html, routing::get};
use cornucopia::queries::{self, albums::Album};

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/", get(index))
}

#[derive(Template)]
#[template(path = "albums/index.html")]
struct Index<'a> {
    albums: &'a Vec<Album>,
}

async fn index(state: State<AppState>) -> Html<String> {
    let albums = queries::albums::get()
        .bind(state.client.as_ref())
        .all()
        .await
        .unwrap();

    Html(Index { albums: &albums }.render().unwrap())
}
