use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

pub type Result<T> = core::result::Result<T, Error>;
#[derive(Debug, Clone)]
pub enum Error {
    LoginFail,
    TicketDeleteFailedIdNotFound { id: u64 },
    AUthFailNoAuthTokenCookie,
    AuthFailTokenWrongFormat,
    AuthFailCtxNotInRequestExt,
}

// region:    --- Error Boilerplate
impl core::fmt::Display for Error {
    fn fmt(&self, fmt: &mut core::fmt::Formatter) -> core::result::Result<(), core::fmt::Error> {
        write!(fmt, "{self:?}")
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        //401 Unauthorized : à utiliser quand le client n’a pas fourni de jeton/cookie
        match self {
            Error::LoginFail => (StatusCode::UNAUTHORIZED, "invalid credentials").into_response(),
            Error::AUthFailNoAuthTokenCookie => {
                (StatusCode::UNAUTHORIZED, "Cookies Not Found").into_response()
            }
            Error::TicketDeleteFailedIdNotFound { id } => {
                (StatusCode::NOT_FOUND, format!("ticket id {id} not found")).into_response()
            }
            Error::AuthFailTokenWrongFormat => {
                (StatusCode::BAD_REQUEST, "auth token has wrong format").into_response()
            }
            Error::AuthFailCtxNotInRequestExt => {
                (StatusCode::UNAUTHORIZED, "auth not in request extenstion").into_response()
            }
        }
    }
}
