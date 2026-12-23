use askama::Template;
use axum::{Router, extract::State, response::Html, routing::get};
use cornucopia::queries::{self, assets::Asset};

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/", get(index))
}

#[derive(Template)]
#[template(path = "assets/index.html")]
struct Index<'a> {
    assets: &'a Vec<Asset>,
}

async fn index(state: State<AppState>) -> Html<String> {
    let assets = queries::assets::get()
        .bind(state.client.as_ref())
        .all()
        .await
        .unwrap()
        .into_iter()
        .take(100)
        .collect();

    Html(Index { assets: &assets }.render().unwrap())
}
