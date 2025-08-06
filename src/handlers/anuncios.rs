use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::{AppError, Result},
    models::{Anuncio, AnuncioResponse, Coordenadas, CreateAnuncioRequest, FiltroProximidade, UpdateAnuncioRequest},
};

#[derive(Debug, Deserialize)]
pub struct ListAnunciosQuery {
    pub categoria: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub raio_metros: Option<f64>,
}

pub async fn create_anuncio(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateAnuncioRequest>,
) -> Result<(StatusCode, Json<AnuncioResponse>)> {
    // Verificar se vendedor e validador existem
    let vendedor_exists = sqlx::query!("SELECT id FROM usuarios WHERE id = $1", payload.vendedor_id)
        .fetch_optional(&pool)
        .await?
        .is_some();

    if !vendedor_exists {
        return Err(AppError::NotFound("Vendedor não encontrado".to_string()));
    }

    let validador_exists = sqlx::query!("SELECT id FROM usuarios WHERE id = $1", payload.validador_id)
        .fetch_optional(&pool)
        .await?
        .is_some();

    if !validador_exists {
        return Err(AppError::NotFound("Validador não encontrado".to_string()));
    }

    let anuncio_id = Uuid::new_v4();
    
    sqlx::query!(
        r#"
        INSERT INTO anuncios (id, nome, descricao, categoria, localizacao, vendedor_id, validador_id)
        VALUES ($1, $2, $3, $4, ST_Point($5, $6), $7, $8)
        "#,
        anuncio_id,
        payload.nome,
        payload.descricao,
        payload.categoria,
        payload.localizacao.longitude,
        payload.localizacao.latitude,
        payload.vendedor_id,
        payload.validador_id
    )
    .execute(&pool)
    .await?;

    // Buscar o anúncio criado
    let anuncio = get_anuncio_by_id(&pool, anuncio_id).await?;

    Ok((StatusCode::CREATED, Json(anuncio.into())))
}

pub async fn get_anuncio(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<AnuncioResponse>> {
    let anuncio = get_anuncio_by_id(&pool, id).await?;
    Ok(Json(anuncio.into()))
}

pub async fn list_anuncios(
    State(pool): State<PgPool>,
    Query(params): Query<ListAnunciosQuery>,
) -> Result<Json<Vec<AnuncioResponse>>> {
    let anuncios = if let (Some(lat), Some(lon), Some(raio)) = (params.latitude, params.longitude, params.raio_metros) {
        // Filtro por proximidade geográfica
        if let Some(categoria) = params.categoria {
            sqlx::query!(
                r#"
                SELECT 
                    id, nome, descricao, categoria, 
                    ST_X(localizacao::geometry) as longitude,
                    ST_Y(localizacao::geometry) as latitude,
                    vendedor_id, comprador_id, validador_id, created_at, updated_at
                FROM anuncios
                WHERE categoria = $1 
                AND ST_DWithin(localizacao, ST_Point($2, $3), $4)
                ORDER BY created_at DESC
                "#,
                categoria,
                lon,
                lat,
                raio
            )
            .fetch_all(&pool)
            .await?
        } else {
            sqlx::query!(
                r#"
                SELECT 
                    id, nome, descricao, categoria, 
                    ST_X(localizacao::geometry) as longitude,
                    ST_Y(localizacao::geometry) as latitude,
                    vendedor_id, comprador_id, validador_id, created_at, updated_at
                FROM anuncios
                WHERE ST_DWithin(localizacao, ST_Point($1, $2), $3)
                ORDER BY created_at DESC
                "#,
                lon,
                lat,
                raio
            )
            .fetch_all(&pool)
            .await?
        }
    } else if let Some(categoria) = params.categoria {
        // Filtro apenas por categoria
        sqlx::query!(
            r#"
            SELECT 
                id, nome, descricao, categoria, 
                ST_X(localizacao::geometry) as longitude,
                ST_Y(localizacao::geometry) as latitude,
                vendedor_id, comprador_id, validador_id, created_at, updated_at
            FROM anuncios
            WHERE categoria = $1
            ORDER BY created_at DESC
            "#,
            categoria
        )
        .fetch_all(&pool)
        .await?
    } else {
        // Sem filtros
        sqlx::query!(
            r#"
            SELECT 
                id, nome, descricao, categoria, 
                ST_X(localizacao::geometry) as longitude,
                ST_Y(localizacao::geometry) as latitude,
                vendedor_id, comprador_id, validador_id, created_at, updated_at
            FROM anuncios
            ORDER BY created_at DESC
            "#
        )
        .fetch_all(&pool)
        .await?
    };

    let response: Vec<AnuncioResponse> = anuncios
        .into_iter()
        .map(|row| AnuncioResponse {
            id: row.id,
            nome: row.nome,
            descricao: row.descricao,
            categoria: row.categoria,
            localizacao: Coordenadas {
                latitude: row.latitude.unwrap_or(0.0),
                longitude: row.longitude.unwrap_or(0.0),
            },
            vendedor_id: row.vendedor_id,
            comprador_id: row.comprador_id,
            validador_id: row.validador_id,
            created_at: row.created_at.unwrap(),
            updated_at: row.updated_at.unwrap(),
        })
        .collect();

    Ok(Json(response))
}

pub async fn update_anuncio(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateAnuncioRequest>,
) -> Result<Json<AnuncioResponse>> {
    // Verificar se o anúncio existe
    let existing_anuncio = get_anuncio_by_id(&pool, id).await?;

    // Verificar se comprador existe (se fornecido)
    if let Some(comprador_id) = payload.comprador_id {
        let comprador_exists = sqlx::query!("SELECT id FROM usuarios WHERE id = $1", comprador_id)
            .fetch_optional(&pool)
            .await?
            .is_some();

        if !comprador_exists {
            return Err(AppError::NotFound("Comprador não encontrado".to_string()));
        }
    }

    // Verificar se validador existe (se fornecido)
    if let Some(validador_id) = payload.validador_id {
        let validador_exists = sqlx::query!("SELECT id FROM usuarios WHERE id = $1", validador_id)
            .fetch_optional(&pool)
            .await?
            .is_some();

        if !validador_exists {
            return Err(AppError::NotFound("Validador não encontrado".to_string()));
        }
    }

    // Atualizar campos
    let nome = payload.nome.unwrap_or(existing_anuncio.nome);
    let descricao = payload.descricao.unwrap_or(existing_anuncio.descricao);
    let categoria = payload.categoria.unwrap_or(existing_anuncio.categoria);
    let localizacao = payload.localizacao.unwrap_or(existing_anuncio.localizacao);
    let validador_id = payload.validador_id.unwrap_or(existing_anuncio.validador_id);

    sqlx::query!(
        r#"
        UPDATE anuncios
        SET nome = $1, descricao = $2, categoria = $3, 
            localizacao = ST_Point($4, $5), comprador_id = $6, 
            validador_id = $7, updated_at = NOW()
        WHERE id = $8
        "#,
        nome,
        descricao,
        categoria,
        localizacao.longitude,
        localizacao.latitude,
        payload.comprador_id,
        validador_id,
        id
    )
    .execute(&pool)
    .await?;

    let anuncio = get_anuncio_by_id(&pool, id).await?;
    Ok(Json(anuncio.into()))
}

pub async fn delete_anuncio(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let result = sqlx::query!("DELETE FROM anuncios WHERE id = $1", id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Anúncio não encontrado".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn associar_comprador(
    State(pool): State<PgPool>,
    Path((anuncio_id, comprador_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<AnuncioResponse>> {
    // Verificar se anúncio existe
    let _anuncio = get_anuncio_by_id(&pool, anuncio_id).await?;

    // Verificar se comprador existe
    let comprador_exists = sqlx::query!("SELECT id FROM usuarios WHERE id = $1", comprador_id)
        .fetch_optional(&pool)
        .await?
        .is_some();

    if !comprador_exists {
        return Err(AppError::NotFound("Comprador não encontrado".to_string()));
    }

    sqlx::query!(
        "UPDATE anuncios SET comprador_id = $1, updated_at = NOW() WHERE id = $2",
        comprador_id,
        anuncio_id
    )
    .execute(&pool)
    .await?;

    let anuncio = get_anuncio_by_id(&pool, anuncio_id).await?;
    Ok(Json(anuncio.into()))
}

// Função auxiliar para buscar anúncio por ID
async fn get_anuncio_by_id(pool: &PgPool, id: Uuid) -> Result<Anuncio> {
    let row = sqlx::query!(
        r#"
        SELECT 
            id, nome, descricao, categoria, 
            ST_X(localizacao::geometry) as longitude,
            ST_Y(localizacao::geometry) as latitude,
            vendedor_id, comprador_id, validador_id, created_at, updated_at
        FROM anuncios
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Anúncio não encontrado".to_string()))?;

    Ok(Anuncio {
        id: row.id,
        nome: row.nome,
        descricao: row.descricao,
        categoria: row.categoria,
        localizacao: Coordenadas {
            latitude: row.latitude.unwrap_or(0.0),
            longitude: row.longitude.unwrap_or(0.0),
        },
        vendedor_id: row.vendedor_id,
        comprador_id: row.comprador_id,
        validador_id: row.validador_id,
        created_at: row.created_at.unwrap(),
        updated_at: row.updated_at.unwrap(),
    })
}

