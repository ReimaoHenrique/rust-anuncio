# Microserviço Backend para Anúncios

Um microserviço backend desenvolvido em Rust para gerenciamento de anúncios com suporte a localização geográfica.

## Características

- **Framework**: Axum (web framework assíncrono)
- **Banco de dados**: PostgreSQL com PostGIS para dados geográficos
- **ORM**: SQLx para queries assíncronas
- **Serialização**: Serde para JSON
- **Logging**: Tracing
- **CORS**: Habilitado para todas as origens

## Entidades

### Usuários
- ID (UUID)
- Nome
- Email (único)
- Tipo (vendedor, comprador, validador)
- Timestamps de criação e atualização

### Anúncios
- ID (UUID)
- Nome do item
- Descrição
- Categoria
- Localização geográfica (latitude/longitude)
- Referências para vendedor, comprador (opcional) e validador
- Timestamps de criação e atualização

## Configuração

1. **Instalar PostgreSQL com PostGIS**:
```bash
# Ubuntu/Debian
sudo apt-get install postgresql postgresql-contrib postgis

# Criar banco de dados
sudo -u postgres createdb anuncios_db
sudo -u postgres psql anuncios_db -c "CREATE EXTENSION postgis;"
```

2. **Configurar variáveis de ambiente**:
```bash
cp .env.example .env
# Editar .env com suas configurações
```

3. **Executar o projeto**:
```bash
cargo run
```

## API Endpoints

### Usuários

- `POST /usuarios` - Criar usuário
- `GET /usuarios` - Listar usuários
- `GET /usuarios/{id}` - Buscar usuário por ID
- `PUT /usuarios/{id}` - Atualizar usuário
- `DELETE /usuarios/{id}` - Deletar usuário

### Anúncios

- `POST /anuncios` - Criar anúncio
- `GET /anuncios` - Listar anúncios (com filtros opcionais)
- `GET /anuncios/{id}` - Buscar anúncio por ID
- `PUT /anuncios/{id}` - Atualizar anúncio
- `DELETE /anuncios/{id}` - Deletar anúncio
- `PUT /anuncios/{anuncio_id}/comprador/{comprador_id}` - Associar comprador

### Filtros de Busca

A listagem de anúncios suporta os seguintes parâmetros de query:

- `categoria` - Filtrar por categoria
- `latitude`, `longitude`, `raio_metros` - Filtro por proximidade geográfica

Exemplo:
```
GET /anuncios?categoria=imovel&latitude=-23.5505&longitude=-46.6333&raio_metros=5000
```

### Health Check

- `GET /health` - Verificar status do serviço

## Exemplos de Uso

### Criar Usuário
```bash
curl -X POST http://localhost:3000/usuarios \
  -H "Content-Type: application/json" \
  -d '{
    "nome": "João Silva",
    "email": "joao@email.com",
    "tipo": "vendedor"
  }'
```

### Criar Anúncio
```bash
curl -X POST http://localhost:3000/anuncios \
  -H "Content-Type: application/json" \
  -d '{
    "nome": "Apartamento 2 quartos",
    "descricao": "Apartamento bem localizado",
    "categoria": "imovel",
    "localizacao": {
      "latitude": -23.5505,
      "longitude": -46.6333
    },
    "vendedor_id": "uuid-do-vendedor",
    "validador_id": "uuid-do-validador"
  }'
```

### Buscar Anúncios por Proximidade
```bash
curl "http://localhost:3000/anuncios?latitude=-23.5505&longitude=-46.6333&raio_metros=1000"
```

## Estrutura do Projeto

```
src/
├── main.rs              # Ponto de entrada da aplicação
├── lib.rs               # Módulos da biblioteca
├── database/            # Configuração do banco de dados
├── errors/              # Tratamento de erros
├── handlers/            # Handlers das rotas
├── models/              # Modelos de dados
└── routes/              # Configuração das rotas

migrations/              # Migrations SQL
├── 001_initial_setup.sql
└── 002_anuncios_table.sql
```

## Desenvolvimento

### Executar em modo de desenvolvimento
```bash
RUST_LOG=debug cargo run
```

### Executar testes
```bash
cargo test
```

### Verificar código
```bash
cargo clippy
cargo fmt
```

## Suporte a JWT

O projeto está preparado para suporte a autenticação JWT através do header `Authorization`, mas a implementação da autenticação não está incluída neste MVP.

## Licença

Este projeto é um MVP (Minimum Viable Product) para demonstração.

