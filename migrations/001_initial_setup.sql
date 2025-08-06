-- Migration 001: Initial setup with PostGIS and users table

-- Enable PostGIS extension
CREATE EXTENSION IF NOT EXISTS postgis;

-- Create enum for user types
CREATE TYPE tipo_usuario AS ENUM ('vendedor', 'comprador', 'validador');

-- Create users table
CREATE TABLE usuarios (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    nome VARCHAR(255) NOT NULL,
    email VARCHAR(255) NOT NULL UNIQUE,
    tipo tipo_usuario NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Create index on email for faster lookups
CREATE INDEX idx_usuarios_email ON usuarios(email);

-- Create index on tipo for filtering
CREATE INDEX idx_usuarios_tipo ON usuarios(tipo);

