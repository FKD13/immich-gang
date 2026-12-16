use axum::{Router, response::Html, routing::get};

pub fn routes() -> Router {
    let router = Router::new().route("/", get(index));

    return router;
}

async fn index() -> Html<()> {
    Html(())
}
