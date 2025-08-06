-- Migration 002: Create anuncios table with geographic support

-- Create anuncios table
CREATE TABLE anuncios (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    nome VARCHAR(255) NOT NULL,
    descricao TEXT NOT NULL,
    categoria VARCHAR(100) NOT NULL,
    localizacao GEOGRAPHY(POINT, 4326) NOT NULL,
    vendedor_id UUID NOT NULL REFERENCES usuarios(id) ON DELETE CASCADE,
    comprador_id UUID REFERENCES usuarios(id) ON DELETE SET NULL,
    validador_id UUID NOT NULL REFERENCES usuarios(id) ON DELETE CASCADE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Create spatial index for geographic queries
CREATE INDEX idx_anuncios_localizacao ON anuncios USING GIST(localizacao);

-- Create indexes for foreign keys
CREATE INDEX idx_anuncios_vendedor_id ON anuncios(vendedor_id);
CREATE INDEX idx_anuncios_comprador_id ON anuncios(comprador_id);
CREATE INDEX idx_anuncios_validador_id ON anuncios(validador_id);

-- Create index on categoria for filtering
CREATE INDEX idx_anuncios_categoria ON anuncios(categoria);

-- Create index on created_at for sorting
CREATE INDEX idx_anuncios_created_at ON anuncios(created_at DESC);

