// The file declares `http` itself, so a path that starts with it is its own module.
mod http;
use http::Method;

pub fn call() {
    http::get();
}
