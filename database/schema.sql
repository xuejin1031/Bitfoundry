-- Data Alchemist database schema for PostgreSQL

CREATE TABLE IF NOT EXISTS users (
    id BIGSERIAL PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    level INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS player_assets (
    user_id BIGINT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    gold BIGINT NOT NULL DEFAULT 0,
    total_data BIGINT NOT NULL DEFAULT 0,
    storage_capacity BIGINT NOT NULL DEFAULT 500,
    used_storage BIGINT NOT NULL DEFAULT 0,
    current_cpu INTEGER NOT NULL DEFAULT 1,
    current_ram INTEGER NOT NULL DEFAULT 2,
    gold_efficiency_level INTEGER NOT NULL DEFAULT 1,
    collector_level INTEGER NOT NULL DEFAULT 0,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS scripts (
    id BIGSERIAL PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    script_type VARCHAR(50) NOT NULL,
    efficiency_rate DECIMAL(5,2) NOT NULL DEFAULT 1.00,
    level INTEGER NOT NULL DEFAULT 1,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS market_history (
    id BIGSERIAL PRIMARY KEY,
    event_time TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    event_name VARCHAR(100) NOT NULL,
    price_modifier DECIMAL(5,2) NOT NULL,
    description TEXT,
    data_type VARCHAR(50) NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_market_history_event_time ON market_history(event_time);
CREATE INDEX IF NOT EXISTS idx_scripts_user_id ON scripts(user_id);
