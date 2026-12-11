use std::net::TcpListener;
use std::sync::Arc;

use matara_core::PRODUCT_NAME;
use matara_server::app::App;
use matara_server::http;

/// Default address. Override with the `MATARA_ADDR` environment variable.
const DEFAULT_ADDR: &str = "127.0.0.1:7878";

fn main() {
    let addr = std::env::var("MATARA_ADDR").unwrap_or_else(|_| DEFAULT_ADDR.to_owned());
    let listener = match TcpListener::bind(&addr) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("{PRODUCT_NAME}: could not listen on {addr}: {error}");
            eprintln!("Set MATARA_ADDR to another address, for example MATARA_ADDR=127.0.0.1:8080");
            std::process::exit(1);
        }
    };
    println!("{PRODUCT_NAME} is running. Open http://{addr} in your browser.");
    println!("Press Ctrl+C to stop. Sessions are kept in memory only.");

    let app = Arc::new(App::new());
    let handler = Arc::new(move |request: &http::Request| app.handle(request));
    if let Err(error) = http::serve(listener, handler) {
        eprintln!("{PRODUCT_NAME}: server error: {error}");
        std::process::exit(1);
    }
}
