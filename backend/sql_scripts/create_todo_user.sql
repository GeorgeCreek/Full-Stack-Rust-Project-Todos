-- Create database if it doesn't exist
SELECT 'CREATE DATABASE todo_database'
WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = 'todo_database')\gexec

-- Create user todo_user with password if it doesn't exist
DO $$
BEGIN
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'todo_user') THEN
        CREATE USER todo_user WITH PASSWORD 'todo_password';
    END IF;
END
$$;

-- Connect to the database to grant privileges
\c todo_database

-- Grant schema permissions
GRANT CREATE ON SCHEMA public TO todo_user;
GRANT USAGE ON SCHEMA public TO todo_user;

-- Grant privileges on database
GRANT ALL PRIVILEGES ON DATABASE todo_database TO todo_user;

-- Grant privileges on all existing tables
GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO todo_user;

-- Grant privileges on all existing sequences
GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO todo_user;

-- Grant default privileges for future tables
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON TABLES TO todo_user;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON SEQUENCES TO todo_user;
