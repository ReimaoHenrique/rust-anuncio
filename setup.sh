#!/bin/bash

echo "🚀 Configurando Microserviço de Anúncios"

# Verificar se PostgreSQL está instalado
if ! command -v psql &> /dev/null; then
    echo "📦 Instalando PostgreSQL e PostGIS..."
    sudo apt-get update
    sudo apt-get install -y postgresql postgresql-contrib postgis
fi

# Verificar se Rust está instalado
if ! command -v cargo &> /dev/null; then
    echo "🦀 Instalando Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source ~/.cargo/env
fi

# Verificar se build-essential está instalado
if ! command -v gcc &> /dev/null; then
    echo "🔧 Instalando build-essential..."
    sudo apt-get install -y build-essential
fi

# Criar banco de dados
echo "🗄️ Configurando banco de dados..."
sudo -u postgres createdb anuncios_db 2>/dev/null || echo "Banco já existe"
sudo -u postgres psql anuncios_db -c "CREATE EXTENSION IF NOT EXISTS postgis;" 2>/dev/null || echo "PostGIS já habilitado"

# Configurar usuário do banco (opcional)
echo "👤 Configurando usuário do banco..."
sudo -u postgres psql -c "CREATE USER anuncios_user WITH PASSWORD 'anuncios_pass';" 2>/dev/null || echo "Usuário já existe"
sudo -u postgres psql -c "GRANT ALL PRIVILEGES ON DATABASE anuncios_db TO anuncios_user;" 2>/dev/null

# Atualizar .env se necessário
if [ ! -f .env ]; then
    echo "📝 Criando arquivo .env..."
    cp .env.example .env
fi

echo "✅ Setup concluído!"
echo ""
echo "Para executar o projeto:"
echo "1. Ajuste as configurações no arquivo .env se necessário"
echo "2. Execute: cargo run"
echo ""
echo "O servidor estará disponível em: http://localhost:3000"
echo "Health check: http://localhost:3000/health"

