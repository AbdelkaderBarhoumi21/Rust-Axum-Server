use axum::{
    Json, Router,
    extract::{Path, Query},
    http::{Method, Uri},
    middleware,
    response::{Html, IntoResponse, Response},
    routing::{get, get_service},
};
use serde::Deserialize;
use serde_json::json;
use std::net::SocketAddr;
use tower_cookies::CookieManagerLayer;
use tower_http::services::{ServeDir, ServeFile};
use uuid::Uuid;

// Import your local modules
mod ctx;
mod error;
mod log;
mod model;
mod web;
use crate::{ctx::Ctx, model::ModelController};

// Re-export Error and Result so you can use them everywhere
pub use self::error::{Error, Result};

#[tokio::main] // This macro starts the Tokio async runtime (needed for Axum).
async fn main() -> Result<()> {
    // Initialize your application "model controller" (business logic layer).
    let mc = ModelController::new();

    // -----------------------------
    // Build the main application router
    // -----------------------------
    let routes_all = Router::new()
        // Add the "hello" test routes (/hello and /hello2/:name)
        .merge(routes_hello())
        // Add login routes (from your web::routes_login module)
        .merge(web::routes_login::routes())
        // Nest all ticket routes under /api (e.g., /api/tickets)
        .nest("/api", web::routes_tickets::routes(mc.clone()))
        // Global response middleware: every response goes through main_reponse_mapper
        .layer(middleware::map_response(main_reponse_mapper))
        // Middleware for context resolver: injects Ctx (user info) into request extensions
        .layer(middleware::from_fn_with_state(
            mc.clone(),                    // pass the model controller as state
            web::mw_auth::mw_ctx_reslover, // the middleware function
        ))
        // Add a layer to manage cookies automatically
        .layer(CookieManagerLayer::new())
        // Serve static files (fallback service: used when no route matches)
        .fallback_service(routes_static());

    // -----------------------------
    // Setup the server address
    // -----------------------------
    let addr = SocketAddr::from(([127, 0, 0, 1], 8083));
    println!("->> LISTENING on http://{addr}\n");

    // -----------------------------
    // Start the server
    // -----------------------------
    // New style in Axum 0.7: use TcpListener + axum::serve
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, routes_all).await.unwrap();

    Ok(())
}

// -----------------------------
// Middleware that logs all responses
// -----------------------------
async fn main_reponse_mapper(
    ctx: Option<Ctx>,
    req_method: Method,
    uri: Uri,
    res: Response,
) -> Response {
    println!("->> {:12} - main_reponse_mapper", "RES_MAPPER");
    let uuid = Uuid::new_v4();
    //Get the eventual reponse error
    let service_error = res.extensions().get::<Error>();
    let client_status_error = service_error.map(|se| se.client_status_and_error());
    //if client error build the new reponse
    let error_reponse = client_status_error
        .as_ref()
        .map(|(status_code, client_error)| {
            let client_error_body = json!(
                {"error":{
                    "type":client_error.as_ref(),
                    "req_uuid":uuid.to_string(),

                }}
            );
            println!("  ->> client_error_body : {client_error_body}");
            //build the new response from tyhe client_error_boyd
            //deref because status_code is ref &StausCode
            (*status_code, Json(client_error_body)).into_response()
        });

    res // return the response unchanged
}

// -----------------------------
// Routes for hello endpoints
// -----------------------------
fn routes_hello() -> Router {
    Router::new()
        .route("/hello", get(handler_hello)) // GET /hello
        .route("/hello2/:name", get(handler_hello2)) // GET /hello2/mike
}

// -----------------------------
// Static file server
// -----------------------------
fn routes_static() -> Router {
    // Serve all files under "./" (project root).
    // If not found, fallback to "dist/index.html" (useful for SPA apps).
    let static_dir = ServeDir::new("./").not_found_service(ServeFile::new("./dist/index.html"));

    Router::new().nest_service("/", get_service(static_dir))
}

// -----------------------------
// Struct for query params in /hello?name=...
// -----------------------------
#[derive(Debug, Deserialize)]
struct HelloParams {
    name: Option<String>, // optional query parameter "name"
}

// -----------------------------
// Handler for GET /hello?name=Jen
// -----------------------------
async fn handler_hello(Query(params): Query<HelloParams>) -> impl IntoResponse {
    println!("->> {:<12} - handler_hello - {params:?}", "HANDLER");

    // If query param 'name' is provided, use it. Otherwise fallback to "World!"
    let name = params.name.as_deref().unwrap_or("World!");

    Html(format!("hello <strong>{name}</strong>"))
}

// -----------------------------
// Handler for GET /hello2/mike
// -----------------------------
async fn handler_hello2(Path(name): Path<String>) -> impl IntoResponse {
    println!("->> {:<12} - handler_hello2 - {name:?}", "HANDLER");

    Html(format!("Hello2 <strong> {name} </strong>"))
}
