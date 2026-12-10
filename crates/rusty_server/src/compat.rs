//! Côté serveur du standard de compatibilité (voir `rusty_core::compat`) :
//!
//! - [`info_response`] : réponse de `GET /api/info` (programme, version, protocole,
//!   protocole minimal des programmes, capacités) ;
//! - [`guard`] : refuse en 426 une requête dont l'en-tête `X-Rusty-Protocol` est plus ancien
//!   que `min_client_protocol` (un navigateur n'envoie pas l'en-tête : jamais refusé) ;
//! - [`unknown_api`] : réponse 404 standard d'une requête `/api/…` que le serveur ne connaît
//!   pas (à brancher en `fallback`), pour que le programme dise « mettre à jour le serveur ».
//!
//! Usage (axum) :
//! ```ignore
//! let info = Arc::new(ApiInfo { app: "…".into(), version: VERSION.into(), protocol: 1, min_client_protocol: 1, features });
//! Router::new()
//!     .route("/api/info", get({ let i = info.clone(); move || async move { compat::info_response(&i) } }))
//!     .fallback({ let i = info.clone(); move |uri: Uri| async move { compat::unknown_api(&i, uri.path()) } })
//!     .layer(axum::middleware::from_fn({ let i = info.clone(); move |req, next| compat::guard(i.clone(), req, next) }))
//! ```

use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use rusty_core::compat::{ApiError, ApiInfo, CLIENT_TOO_OLD, PROTOCOL_HEADER, UNKNOWN_API};
use std::sync::Arc;

fn json(status: StatusCode, body: String) -> Response {
    let mut res = (status, body).into_response();
    res.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
    res
}

/// `GET /api/info` : ce que le serveur dit de lui-même (sans connexion, rien de privé).
pub fn info_response(info: &ApiInfo) -> Response {
    json(StatusCode::OK, serde_json::to_string(info).unwrap_or_default())
}

/// Requête inconnue : sous `/api/`, l'erreur standard `unknown_api` (404) ; ailleurs, un 404
/// simple (page web).
pub fn unknown_api(info: &ApiInfo, path: &str) -> Response {
    if path.starts_with("/api/") {
        log::info!("Requête inconnue {path} (programme plus récent que le serveur ?)");
        json(StatusCode::NOT_FOUND, serde_json::to_string(&ApiError::new(UNKNOWN_API, info)).unwrap_or_default())
    } else {
        StatusCode::NOT_FOUND.into_response()
    }
}

/// Protocole annoncé par la requête (`None` : en-tête absent, navigateur ou ancien programme).
pub fn client_protocol(headers: &axum::http::HeaderMap) -> Option<u32> {
    headers.get(PROTOCOL_HEADER).and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse().ok())
}

/// Intergiciel : programme trop ancien → 426 `client_too_old` ; sinon la requête continue.
pub async fn guard(info: Arc<ApiInfo>, req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    if let Some(p) = client_protocol(req.headers()) {
        if p < info.min_client_protocol {
            log::info!("Programme refusé : protocole {p} < {}", info.min_client_protocol);
            return json(StatusCode::UPGRADE_REQUIRED, serde_json::to_string(&ApiError::new(CLIENT_TOO_OLD, &info)).unwrap_or_default());
        }
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_errors_carry_the_server_identity() {
        let info = ApiInfo { app: "srv".into(), version: "0.14.0".into(), protocol: 2, min_client_protocol: 2, features: vec![] };
        let res = unknown_api(&info, "/api/nouveau");
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        assert_eq!(res.headers().get(header::CONTENT_TYPE).unwrap(), "application/json");
        assert_eq!(unknown_api(&info, "/page").headers().get(header::CONTENT_TYPE), None);
        let mut h = axum::http::HeaderMap::new();
        assert_eq!(client_protocol(&h), None);
        h.insert(PROTOCOL_HEADER, HeaderValue::from_static(" 3 "));
        assert_eq!(client_protocol(&h), Some(3));
    }
}
