use askama::Template;
use axum::{Router, extract::State, response::Html, routing::get};
use cornucopia::queries::neighbors::GetAll;

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/", get(index))
}

#[derive(Template)]
#[template(path = "neighbors/index.html")]
struct Index<'a> {
    neighbors: &'a Vec<GetAll>,
}

async fn index(state: State<AppState>) -> Html<String> {
    let neighbors = cornucopia::queries::neighbors::get_all()
        .bind(state.client.as_ref())
        .all()
        .await
        .unwrap();

    Html(
        Index {
            neighbors: &neighbors,
        }
        .render()
        .unwrap(),
    )
}
