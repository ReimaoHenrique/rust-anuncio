use axum::{
    routing::{delete, get, post, put},
    Router,
};
use sqlx::PgPool;
use tower_http::cors::CorsLayer;

use crate::handlers::{
    anuncios::{
        associar_comprador, create_anuncio, delete_anuncio, get_anuncio, list_anuncios,
        update_anuncio,
    },
    usuarios::{create_usuario, delete_usuario, get_usuario, list_usuarios, update_usuario},
};

pub fn create_routes(pool: PgPool) -> Router {
    Router::new()
        // Rotas para usuários
        .route("/usuarios", post(create_usuario))
        .route("/usuarios", get(list_usuarios))
        .route("/usuarios/:id", get(get_usuario))
        .route("/usuarios/:id", put(update_usuario))
        .route("/usuarios/:id", delete(delete_usuario))
        // Rotas para anúncios
        .route("/anuncios", post(create_anuncio))
        .route("/anuncios", get(list_anuncios))
        .route("/anuncios/:id", get(get_anuncio))
        .route("/anuncios/:id", put(update_anuncio))
        .route("/anuncios/:id", delete(delete_anuncio))
        // Rota para associar comprador a anúncio
        .route("/anuncios/:anuncio_id/comprador/:comprador_id", put(associar_comprador))
        // Health check
        .route("/health", get(health_check))
        .with_state(pool)
        .layer(CorsLayer::permissive())
}

async fn health_check() -> &'static str {
    "OK"
}

