use crate::ctx::Ctx;
use crate::model::ModelController;
use crate::web::AUTH_TOKEN;
use crate::{Error, Result};
use async_trait::async_trait;
use axum::RequestPartsExt;
use axum::body::Body;
use axum::extract::{FromRequestParts, State};
use axum::http::Request;
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::Response;
use axum::routing::get;
use lazy_regex::regex_captures;
use tower_cookies::{Cookie, Cookies};
//FromRequestParts Extractor for Ctx: Used to allow handlers/middlewares to request a Ctx (or Result<Ctx>) as a parameter;
//it reads what the resolver has stored in extensions.
//mw_requrie_auth: retrieves this Result<Ctx> (via the extractor), logs, and refuses if it is an error, otherwise lets it pass.
pub async fn mw_requrie_auth(ctx: Result<Ctx>, req: Request<Body>, next: Next) -> Result<Response> {
    println!("->> {:<12} - mw_require_auth - {ctx:?}", "MIDDLEWARE");

    ctx?;

    Ok(next.run(req).await)
}
//mw_ctx_reslover: Reads the AUTH_TOKEN cookie, tries to parse it and puts a Result<Ctx> in the request extensions.

pub async fn mw_ctx_reslover(
    mc: State<ModelController>,
    cookies: Cookies,
    mut req: Request<Body>,
    next: Next,
) -> Result<Response> {
    println!("->> {:<12} - mw_ctx_resolver", "MIDDLEWARE");
    let auth_token = cookies.get(AUTH_TOKEN).map(|c| c.value().to_string());
    //compute Result <Ctx>
    let result_ctx = match auth_token
        .ok_or(Error::AUthFailNoAuthTokenCookie)
        .and_then(parse_token)
    {
        Ok((user_id, exp, sign)) => Ok(Ctx::new(user_id)),
        Err(e) => Err(e),
    };
    // Remove the cookie if something went wrong other than NoAuthTokenCookie.
    if result_ctx.is_err() && !matches!(result_ctx, Err(Error::AUthFailNoAuthTokenCookie)) {
        cookies.remove(Cookie::named(AUTH_TOKEN));
    }
    //store the ctx_result in the request extension
    req.extensions_mut().insert(result_ctx);

    Ok(next.run(req).await)
}

#[async_trait]
impl<S: Send + Sync> FromRequestParts<S> for Ctx {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self> {
        println!("->> {:<12} - Ctx", "EXTRACTOR");
        parts
            .extensions
            .get::<Result<Ctx>>()
            .ok_or(Error::AuthFailCtxNotInRequestExt)?
            .clone()
    }
}

//parse a token of format user-[user-id].[epiration].[signature]
//Returns (suer_ie,expiration,signature)

fn parse_token(token: String) -> Result<(u64, String, String)> {
    let (_whole, user_id, exp, sign) = regex_captures!(r#"^user-(\d+)\.(.+)\.(.+)"#, &token)
        .ok_or(Error::AuthFailTokenWrongFormat)?;

    let user_id: u64 = user_id
        .parse()
        .map_err(|_| Error::AuthFailTokenWrongFormat)?;

    Ok((user_id, exp.to_string(), sign.to_string()))
}

// pub async fn mw_requrie_auth(cookie: Cookies, req: Request<Body>, next: Next) -> Result<Response> {
//     println!("->> {:<12} - mw_require_auth", "MIDDLEWARE");

//     let auth_token = cookie.get(AUTH_TOKEN).map(|c| c.value().to_string());
//     //Parse Token
//     let (user_id, exp, sign) = auth_token
//         .ok_or(Error::AUthFailNoAuthTokenCookie)
//         .and_then(parse_token)?;
// token compoents validation

//     Ok(next.run(req).await)
// }
//extractor is called twice when middelware and when create a ticket /list /delete
//we want to optimize

// #[async_trait]
// impl<S: Send + Sync> FromRequestParts<S> for Ctx {
//     type Rejection = Error;

//     async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self> {
//         //S is the State passed to routeur (using with_state(...))
//         //use the cookies extractor
//         let cookie = parts.extract::<Cookies>().await.unwrap();
//         let auth_token = cookie.get(AUTH_TOKEN).map(|c| c.value().to_string());
//         //Parse Token
//         let (user_id, exp, sign) = auth_token
//             .ok_or(Error::AUthFailNoAuthTokenCookie)
//             .and_then(parse_token)?;

//         //TODO Token Components valdiation .

//         Ok(Ctx::new(user_id))
//     }
// }
