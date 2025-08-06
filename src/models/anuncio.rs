use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coordenadas {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Anuncio {
    pub id: Uuid,
    pub nome: String,
    pub descricao: String,
    pub categoria: String,
    #[sqlx(skip)]
    pub localizacao: Coordenadas,
    pub vendedor_id: Uuid,
    pub comprador_id: Option<Uuid>,
    pub validador_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateAnuncioRequest {
    pub nome: String,
    pub descricao: String,
    pub categoria: String,
    pub localizacao: Coordenadas,
    pub vendedor_id: Uuid,
    pub validador_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAnuncioRequest {
    pub nome: Option<String>,
    pub descricao: Option<String>,
    pub categoria: Option<String>,
    pub localizacao: Option<Coordenadas>,
    pub comprador_id: Option<Uuid>,
    pub validador_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct FiltroProximidade {
    pub latitude: f64,
    pub longitude: f64,
    pub raio_metros: f64,
}

#[derive(Debug, Serialize)]
pub struct AnuncioResponse {
    pub id: Uuid,
    pub nome: String,
    pub descricao: String,
    pub categoria: String,
    pub localizacao: Coordenadas,
    pub vendedor_id: Uuid,
    pub comprador_id: Option<Uuid>,
    pub validador_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Anuncio> for AnuncioResponse {
    fn from(anuncio: Anuncio) -> Self {
        Self {
            id: anuncio.id,
            nome: anuncio.nome,
            descricao: anuncio.descricao,
            categoria: anuncio.categoria,
            localizacao: anuncio.localizacao,
            vendedor_id: anuncio.vendedor_id,
            comprador_id: anuncio.comprador_id,
            validador_id: anuncio.validador_id,
            created_at: anuncio.created_at,
            updated_at: anuncio.updated_at,
        }
    }
}

