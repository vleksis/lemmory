use axum::Router;
use tower_http::services::ServeDir;
use tower_http::services::ServeFile;

pub fn app() -> Router {
    Router::new()
        .route_service("/", ServeFile::new("templates/demo/index.html"))
        .nest_service("/experimental", ServeDir::new("templates/demo"))
        .nest_service("/static", ServeDir::new("static"))
}
