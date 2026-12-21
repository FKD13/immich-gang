use askama::Template;
use axum::{
    Router,
    extract::State,
    response::{Html, Redirect},
    routing::get,
};
use cornucopia::queries::{self, gangs::Gang};

use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/new", get(new).post(create))
}

#[derive(Template)]
#[template(path = "gangs/index.html")]
struct Index<'a> {
    gangs: &'a Vec<Gang>,
}

#[derive(Template)]
#[template(path = "gangs/new.html")]
struct New {}

async fn index(state: State<AppState>) -> Html<String> {
    let gangs = queries::gangs::get_all()
        .bind(state.client.as_ref())
        .all()
        .await
        .unwrap();

    Html(Index { gangs: &gangs }.render().unwrap())
}

async fn new() -> Html<String> {
    Html(New {}.render().unwrap())
}

async fn create(state: State<AppState>) -> Redirect {
    queries::gangs::insert()
        .bind(state.client.as_ref(), &None)
        .one()
        .await
        .unwrap();

    Redirect::to("/gangs/")
}
