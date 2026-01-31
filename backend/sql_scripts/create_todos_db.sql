-- create_todos_db.sql
-- Run as a superuser (psql): psql -f create_todos_db.sql

-- Create database
CREATE DATABASE todos_db
    WITH OWNER = CURRENT_USER
             ENCODING = 'UTF8'
             LC_COLLATE = 'C'
             LC_CTYPE = 'C'
             TEMPLATE = template0;

\connect todos_db

-- Enable extensions
CREATE EXTENSION IF NOT EXISTS "pgcrypto"; -- provides gen_random_uuid()

-- Users table
CREATE TABLE IF NOT EXISTS app_users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Todos table
CREATE TABLE IF NOT EXISTS todos (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES app_users(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    description TEXT,
    completed BOOLEAN NOT NULL DEFAULT FALSE,
    due_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Trigger to update updated_at on row modification
CREATE OR REPLACE FUNCTION set_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_set_updated_at ON todos;
CREATE TRIGGER trg_set_updated_at
BEFORE UPDATE ON todos
FOR EACH ROW
EXECUTE FUNCTION set_updated_at_column();

-- Indexes
CREATE INDEX IF NOT EXISTS idx_todos_user_completed ON todos(user_id, completed);
CREATE INDEX IF NOT EXISTS idx_todos_due_at ON todos(due_at);

-- Example seed (optional)
INSERT INTO app_users (email, password_hash) 
SELECT 'demo@example.com', 'CHANGE_ME_HASH'
WHERE NOT EXISTS (SELECT 1 FROM app_users WHERE email = 'demo@example.com');
