use axum::{extract::Request, http::StatusCode, middleware::Next, response::Response};

pub async fn log_middleware(req: Request, next: Next) -> Response {
    println!("{} {}", req.method(), req.uri());

    next.run(req).await
}
