use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use minijinja::{context, path_loader, Environment};
use minijinja::value::Serde;
use serde::Serialize;
use std::sync::Arc;
use tokio::net::TcpListener;

#[derive(Serialize, Clone, Debug)]
struct Email {
    sender: String,
    subject: String,
    date: String,
    body: String,
}


pub async fn interface_server(listener: TcpListener) {
    let mut env = Environment::new();
    env.set_loader(path_loader("templates"));
    
    // Define routes
    let app = Router::new()
        .route("/", get(inbox_handler))
        .route("/health", get(|| async { "OK" }))
        .with_state(Arc::new(env));

    axum::serve(listener, app).await.unwrap();
}


async fn inbox_handler(State(env): State<Arc<Environment<'static>>>) -> impl IntoResponse {
    let emails = vec![Email {
        sender: "test@shicheng.lu".into(),
        subject: "Mail".into(),
        date: "2026-12-01 01:01".into(),
        body: "Just a example mail".into(),
    }];

    // Fetch and render the template on each request
    let tmpl = match env.get_template("inbox.html") {
        Ok(t) => t,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };

    match tmpl.render(context!(emails => Serde(&emails))) {
        Ok(html) => Html(html).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}