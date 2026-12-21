use askama::Template;
use axum::{
    Form, Router,
    extract::State,
    response::{Html, Redirect},
    routing::{get, post},
};
use cornucopia::queries;
use cornucopia::queries::neighbors::Neighbor;

use crate::{AppState, dtos::neighbors::CreatePayload};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/new", post(create))
}

#[derive(Template)]
#[template(path = "neighbors/index.html")]
struct Index<'a> {
    neighbors: &'a Vec<Neighbor>,
}

async fn index(state: State<AppState>) -> Html<String> {
    let neighbors = queries::neighbors::get_all()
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

async fn create(state: State<AppState>, Form(json): Form<CreatePayload>) -> Redirect {
    queries::neighbors::insert()
        .bind(state.client.as_ref(), &json.url, &json.alias)
        .one()
        .await
        .unwrap();

    Redirect::to("/neighbors/")
}
