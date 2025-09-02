use axum::{
    Router,
    extract::{Path, Query},
    middleware,
    response::{Html, IntoResponse, Response},
    routing::{get, get_service},
};
use serde::Deserialize;
use std::net::SocketAddr;
use tower_cookies::CookieManagerLayer;
use tower_http::services::{ServeDir, ServeFile};
mod ctx;
mod error;
mod model;
mod web;
use crate::model::ModelController;

//import Error and result from error.rs
pub use self::error::{Error, Result};
#[tokio::main]
async fn main() -> Result<()> {
    //initialize model controlelr
    let mc = ModelController::new();
    //routes api
    //In main, put the resolver before the auth, so that the auth can read the Ctx:
    let routes_all = Router::new()
        .merge(routes_hello())
        .merge(web::routes_login::routes())
        .nest("/api", web::routes_tickets::routes(mc.clone()))
        .layer(middleware::map_response(main_reponse_mapper))
        .layer(middleware::from_fn_with_state(
            mc.clone(),
            web::mw_auth::mw_ctx_reslover,
        ))
        .layer(CookieManagerLayer::new())
        .fallback_service(routes_static());

    // Adresse d'écoute
    let addr = SocketAddr::from(([127, 0, 0, 1], 8083));
    println!("->> LISTENING on http://{addr}\n");

    // New style axum 0.7: TcpListener + axum::serve
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, routes_all).await.unwrap();
    Ok(())
}

async fn main_reponse_mapper(res: Response) -> Response {
    println!("->> {:12} - main_reponse_mapper", "RES_MAPPER");
    println!();
    res
}

//region -- Routes hello
fn routes_hello() -> Router {
    Router::new()
        .route("/hello", get(handler_hello))
        .route("/hello2/:name", get(handler_hello2))
}

fn routes_static() -> Router {
    let static_dir = ServeDir::new("./").not_found_service(ServeFile::new("./dist/index.html")); // SPA fallback

    Router::new().nest_service("/", get_service(static_dir))
}
#[derive(Debug, Deserialize)]
struct HelloParams {
    name: Option<String>,
}
//e.g /hello?name=jen
async fn handler_hello(Query(params): Query<HelloParams>) -> impl IntoResponse {
    println!("->> {:<12} - handler_hello - {params:?}", "HANDLER");
    let name = params.name.as_deref().unwrap_or("World!");

    Html(format!("hello <strong>{name}</strong>"))
}
//e.g /hello2/mike
async fn handler_hello2(Path(name): Path<String>) -> impl IntoResponse {
    println!("->> {:<12} - handler_hello2 - {name:?}", "HANDLER");
    Html(format!("Hello2 <strong> {name} </strong>"))
}
