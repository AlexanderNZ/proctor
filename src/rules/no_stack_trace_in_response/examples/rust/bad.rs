// H1 no-stack-trace-in-response, in Rust: a Debug placeholder or a backtrace inside a response, in
// a place that holds an error. Each line that must be flagged ends with the expect marker. The
// marker is on the line where the placeholder or the `.backtrace()` call starts.
use actix_web::{HttpResponse, ResponseError};
use axum::response::{Html, IntoResponse, Response};
use axum::Json;
use http::StatusCode;
use serde_json::json;

struct AppError(anyhow::Error);

// The functions of an `impl IntoResponse` and an `impl ResponseError` block.

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, format!("{:?}", self.0)).into_response() // proctor: expect
    }
}

struct JsonError(anyhow::Error);

impl axum::response::IntoResponse for JsonError {
    fn into_response(self) -> Response {
        Json(json!({ "error": format!("{:#?}", self.0) })).into_response() // proctor: expect
    }
}

struct ActixError(anyhow::Error);

impl std::fmt::Display for ActixError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed")
    }
}

impl std::fmt::Debug for ActixError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed")
    }
}

impl ResponseError for ActixError {
    fn error_response(&self) -> HttpResponse {
        HttpResponse::InternalServerError().body(format!("{self:?}")) // proctor: expect
    }
}

// An `Err(..)` arm of a match.

fn arm_with_a_status_tuple(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{e:?}")).into_response(), // proctor: expect
    }
}

fn arm_with_json(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => Json(json!({ "body": body })).into_response(),
        Err(e) => Json(json!({ "error": "failed", "detail": format!("{e:#?}") })).into_response(), // proctor: expect
    }
}

fn arm_with_html(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => Html(body).into_response(),
        Err(e) => Html(format!("<pre>{:?}</pre>", e)).into_response(), // proctor: expect
    }
}

fn arm_with_a_width(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, format!("{0:>8?}", e)).into_response(), // proctor: expect
    }
}

fn arm_with_a_full_path(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => (http::StatusCode::BAD_REQUEST, format!("{e:?}")).into_response(), // proctor: expect
    }
}

fn arm_with_a_json_of_a_string(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => Json(format!("{e:?}")).into_response(), // proctor: expect
    }
}

fn arm_with_a_raw_string(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => Html(format!(r#"<pre>{e:?}</pre>"#)).into_response(), // proctor: expect
    }
}

fn arm_with_a_backtrace(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => Json(e.backtrace().to_string()).into_response(), // proctor: expect
    }
}

fn arm_of_actix(result: Result<String, anyhow::Error>) -> HttpResponse {
    match result {
        Ok(body) => HttpResponse::Ok().body(body),
        Err(e) => HttpResponse::InternalServerError().json(json!({ "detail": format!("{e:?}") })), // proctor: expect
    }
}

fn arm_of_actix_with_a_chain(result: Result<String, anyhow::Error>) -> HttpResponse {
    match result {
        Ok(body) => HttpResponse::Ok().body(body),
        Err(e) => HttpResponse::InternalServerError()
            .content_type("text/plain")
            .body(format!("{e:?}")), // proctor: expect
    }
}

// The block of an `if let Err(..)`.

fn if_let(result: Result<String, anyhow::Error>) -> HttpResponse {
    if let Err(e) = result {
        return HttpResponse::BadRequest().body(format!("{e:#?}")); // proctor: expect
    }
    HttpResponse::Ok().finish()
}

// A closure of `.map_err(..)` or `.unwrap_or_else(..)`.

fn map_err(result: Result<String, anyhow::Error>) -> Result<String, (StatusCode, String)> {
    result.map_err(|e| (StatusCode::BAD_REQUEST, format!("{e:?}"))) // proctor: expect
}

fn unwrap_or_else(result: Result<String, anyhow::Error>) -> Html<String> {
    result.map(Html).unwrap_or_else(|e| Html(format!("{e:?}"))) // proctor: expect
}
