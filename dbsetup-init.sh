#!/bin/bash
# dbsetup-init.sh

# Create database if it doesn't exist
psql -U postgres -c "CREATE DATABASE riven_db" 2>/dev/null || true

# Create user if it doesn't exist
psql -U postgres -c "DO \$$
BEGIN
    IF NOT EXISTS (SELECT FROM pg_catalog.pg_roles WHERE rolname = 'riven') THEN
        CREATE USER riven WITH PASSWORD 'riven123';
    END IF;
END
\$$;" 2>/dev/null || true

# Grant privileges on the database
psql -U postgres -c "GRANT ALL PRIVILEGES ON DATABASE riven_db TO riven;"

# Connect to the specific database and grant schema permissions
psql -U postgres -d riven_db -c "
-- Grant connect privilege (important!)
GRANT CONNECT ON DATABASE riven_db TO riven;

-- Grant all privileges on the public schema
GRANT ALL PRIVILEGES ON SCHEMA public TO riven;

-- Grant usage on the public schema (required for creating objects)
GRANT USAGE ON SCHEMA public TO riven;

-- Make user the owner of the public schema (most comprehensive solution)
ALTER SCHEMA public OWNER TO riven;

-- Set default privileges for future objects
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON TABLES TO riven;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON SEQUENCES TO riven;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON FUNCTIONS TO riven;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON TYPES TO riven;
"