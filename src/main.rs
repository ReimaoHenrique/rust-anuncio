use anuncios_backend::{create_pool, create_routes, run_migrations};
use std::env;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configurar logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "anuncios_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Carregar variáveis de ambiente
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:password@localhost:5432/anuncios_db".to_string());
    
    let host = env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = env::var("SERVER_PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("{}:{}", host, port);

    info!("Conectando ao banco de dados...");
    
    // Criar pool de conexões
    let pool = create_pool(&database_url).await?;
    
    info!("Executando migrations...");
    
    // Executar migrations
    if let Err(e) = run_migrations(&pool).await {
        warn!("Erro ao executar migrations: {}", e);
        info!("Continuando sem executar migrations...");
    }

    info!("Configurando rotas...");
    
    // Criar aplicação com rotas
    let app = create_routes(pool)
        .layer(TraceLayer::new_for_http());

    info!("Servidor iniciando em {}", addr);
    
    // Iniciar servidor
    let listener = TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

