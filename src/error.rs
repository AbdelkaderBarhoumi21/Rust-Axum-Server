use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

pub type Result<T> = core::result::Result<T, Error>;
#[derive(Clone, Debug, Serialize, strum_macros::AsRefStr)]
#[serde(tag = "type", content = "data")]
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
        //create a placeholder Axum Response

        let mut response = StatusCode::INTERNAL_SERVER_ERROR.into_response(); //create response object
                                                                              //insert the error into the reponse
        response.extensions_mut().insert(self);
        response
        //401 Unauthorized : à utiliser quand le client n’a pas fourni de jeton/cookie
        // match self {
        //     Error::LoginFail => (StatusCode::UNAUTHORIZED, "invalid credentials").into_response(),
        //     Error::AUthFailNoAuthTokenCookie => {
        //         (StatusCode::UNAUTHORIZED, "Cookies Not Found").into_response()
        //     }
        //     Error::TicketDeleteFailedIdNotFound { id } => {
        //         (StatusCode::NOT_FOUND, format!("ticket id {id} not found")).into_response()
        //     }
        //     Error::AuthFailTokenWrongFormat => {
        //         (StatusCode::BAD_REQUEST, "auth token has wrong format").into_response()
        //     }
        //     Error::AuthFailCtxNotInRequestExt => {
        //         (StatusCode::UNAUTHORIZED, "auth not in request extenstion").into_response()
        //     }
        // }
    }
}
impl Error {
    pub fn client_status_and_error(&self) -> (StatusCode, ClientError) {
        match self {
            //login Fail
            Self::LoginFail => (StatusCode::FORBIDDEN, ClientError::LOGIN_FAIL),

            //Auth
            Self::AUthFailNoAuthTokenCookie
            | Self::AuthFailTokenWrongFormat
            | Self::AuthFailCtxNotInRequestExt => (StatusCode::FORBIDDEN, ClientError::NO_AUTH),
            //Model
            Self::TicketDeleteFailedIdNotFound { id } => {
                (StatusCode::BAD_REQUEST, ClientError::INVALID_PARAMS)
            }
            //FallBack
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ClientError::SERVICE_ERROR,
            ),
        }
    }
}
#[derive(Debug, strum_macros::AsRefStr)]
pub enum ClientError {
    LOGIN_FAIL,
    NO_AUTH,
    INVALID_PARAMS,
    SERVICE_ERROR,
}
