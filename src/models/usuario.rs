use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::Type;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[sqlx(type_name = "tipo_usuario", rename_all = "lowercase")]
pub enum TipoUsuario {
    Vendedor,
    Comprador,
    Validador,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Usuario {
    pub id: Uuid,
    pub nome: String,
    pub email: String,
    pub tipo: TipoUsuario,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateUsuarioRequest {
    pub nome: String,
    pub email: String,
    pub tipo: TipoUsuario,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUsuarioRequest {
    pub nome: Option<String>,
    pub email: Option<String>,
    pub tipo: Option<TipoUsuario>,
}

#[derive(Debug, Serialize)]
pub struct UsuarioResponse {
    pub id: Uuid,
    pub nome: String,
    pub email: String,
    pub tipo: TipoUsuario,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Usuario> for UsuarioResponse {
    fn from(usuario: Usuario) -> Self {
        Self {
            id: usuario.id,
            nome: usuario.nome,
            email: usuario.email,
            tipo: usuario.tipo,
            created_at: usuario.created_at,
            updated_at: usuario.updated_at,
        }
    }
}

