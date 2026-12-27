// H1 no-stack-trace-in-response, in Rust: code that the rule leaves alone.
use actix_web::{HttpResponse, ResponseError};
use axum::response::{Html, IntoResponse, Response};
use axum::Json;
use http::StatusCode;
use serde_json::json;

struct AppError(anyhow::Error);

// Display is what a response may hold: the message and no more.

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        tracing::error!("request failed: {:?}", self.0);
        (StatusCode::INTERNAL_SERVER_ERROR, format!("{}", self.0)).into_response()
    }
}

struct ActixError(anyhow::Error);

impl ResponseError for ActixError {
    fn error_response(&self) -> HttpResponse {
        HttpResponse::InternalServerError().body(format!("{}", self.0))
    }
}

fn display_in_an_arm(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{e}")).into_response(),
    }
}

fn to_string_in_an_arm(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => Json(json!({ "error": e.to_string() })).into_response(),
    }
}

fn fixed_text(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => {
            tracing::error!("could not load the order: {e:?}");
            (StatusCode::INTERNAL_SERVER_ERROR, "could not load the order").into_response()
        }
    }
}

// The alternate form `{:#}` writes the chain of causes, which the rule misses by design, and a
// hex format is not a Debug placeholder.

fn alternate_display(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")).into_response(),
    }
}

fn hex(result: Result<u32, anyhow::Error>) -> Response {
    match result {
        Ok(n) => Json(json!({ "id": format!("{n:x}") })).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{e}")).into_response(),
    }
}

fn a_doubled_brace_is_text(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{{:?}} is the Debug placeholder")).into_response(),
    }
}

// A Debug placeholder outside the places that hold an error.

fn debug_in_an_ok_arm(result: Result<u32, anyhow::Error>) -> Response {
    match result {
        Ok(n) => Json(json!({ "id": format!("{n:?}") })).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{e}")).into_response(),
    }
}

fn debug_in_a_plain_function(id: u32) -> Response {
    Json(json!({ "id": format!("{id:?}") })).into_response()
}

fn debug_in_the_else_of_an_if_let(result: Result<u32, anyhow::Error>) -> HttpResponse {
    if let Err(e) = result {
        return HttpResponse::BadRequest().body(format!("{e}"));
    } else {
        return HttpResponse::Ok().body(format!("{:?}", 1));
    }
}

fn debug_in_a_map_closure(result: Result<u32, anyhow::Error>) -> Result<Html<String>, anyhow::Error> {
    result.map(|n| Html(format!("{n:?}")))
}

// A Debug placeholder that is not in a response: a log call in an `Err` arm, a plain `format!`.

fn log_in_an_arm(result: Result<String, anyhow::Error>) -> Response {
    match result {
        Ok(body) => body.into_response(),
        Err(e) => {
            log::error!("{e:?}");
            let text = format!("{e:?}");
            tracing::warn!("{text}");
            (StatusCode::INTERNAL_SERVER_ERROR, "failed").into_response()
        }
    }
}

fn a_tuple_that_is_not_a_response(result: Result<u32, anyhow::Error>) -> (u32, String) {
    match result {
        Ok(n) => (n, String::new()),
        Err(e) => (1, format!("{e:?}")),
    }
}

fn an_http_response_chain_that_does_not_end_in_a_body(result: Result<u32, anyhow::Error>) -> HttpResponse {
    match result {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => HttpResponse::InternalServerError().insert_header(("x-failed", format!("{e}"))).finish(),
    }
}

// The words in a comment and in a string: Json(format!("{e:?}")).

const WORDS: &str = "{:?}";
