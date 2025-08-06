use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::{AppError, Result},
    models::{CreateUsuarioRequest, UpdateUsuarioRequest, Usuario, UsuarioResponse},
};

pub async fn create_usuario(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateUsuarioRequest>,
) -> Result<(StatusCode, Json<UsuarioResponse>)> {
    let usuario = sqlx::query_as!(
        Usuario,
        r#"
        INSERT INTO usuarios (nome, email, tipo)
        VALUES ($1, $2, $3)
        RETURNING id, nome, email, tipo as "tipo: _", created_at, updated_at
        "#,
        payload.nome,
        payload.email,
        payload.tipo as _
    )
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(usuario.into())))
}

pub async fn get_usuario(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<Json<UsuarioResponse>> {
    let usuario = sqlx::query_as!(
        Usuario,
        r#"
        SELECT id, nome, email, tipo as "tipo: _", created_at, updated_at
        FROM usuarios
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Usuário não encontrado".to_string()))?;

    Ok(Json(usuario.into()))
}

pub async fn list_usuarios(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<UsuarioResponse>>> {
    let usuarios = sqlx::query_as!(
        Usuario,
        r#"
        SELECT id, nome, email, tipo as "tipo: _", created_at, updated_at
        FROM usuarios
        ORDER BY created_at DESC
        "#
    )
    .fetch_all(&pool)
    .await?;

    let response: Vec<UsuarioResponse> = usuarios.into_iter().map(|u| u.into()).collect();
    Ok(Json(response))
}

pub async fn update_usuario(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUsuarioRequest>,
) -> Result<Json<UsuarioResponse>> {
    // Primeiro, verificar se o usuário existe
    let existing_usuario = sqlx::query_as!(
        Usuario,
        r#"
        SELECT id, nome, email, tipo as "tipo: _", created_at, updated_at
        FROM usuarios
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Usuário não encontrado".to_string()))?;

    // Atualizar apenas os campos fornecidos
    let nome = payload.nome.unwrap_or(existing_usuario.nome);
    let email = payload.email.unwrap_or(existing_usuario.email);
    let tipo = payload.tipo.unwrap_or(existing_usuario.tipo);

    let usuario = sqlx::query_as!(
        Usuario,
        r#"
        UPDATE usuarios
        SET nome = $1, email = $2, tipo = $3, updated_at = NOW()
        WHERE id = $4
        RETURNING id, nome, email, tipo as "tipo: _", created_at, updated_at
        "#,
        nome,
        email,
        tipo as _,
        id
    )
    .fetch_one(&pool)
    .await?;

    Ok(Json(usuario.into()))
}

pub async fn delete_usuario(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let result = sqlx::query!("DELETE FROM usuarios WHERE id = $1", id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Usuário não encontrado".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}

