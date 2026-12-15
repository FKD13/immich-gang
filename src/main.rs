use askama::Template;
use axum::{Router, response::Html, routing::get};
use cornucopia::queries::test;
use immich_gang::db_connect;

#[derive(Template)] // this will generate the code...
#[template(path = "test.html")] // using the template in this path, relative
// to the `templates` dir in the crate root
struct TestTemplate<'a> {
    // the name of the struct can be anything
    name: &'a str, // the field name should match the variable name
                   // in your template
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Hello, world!");

    let client = db_connect("oi").await?;

    let tests = test::select_test().bind(&client).all().await?;
    dbg!(&tests);

    // build our application with a single route
    let app = Router::new().route(
        "/",
        get(|| async move { Html(TestTemplate { name: &tests[0] }.render().unwrap()) }),
    );

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
