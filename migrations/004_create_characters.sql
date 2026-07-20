-- migrations/004_create_characters.sql

CREATE TABLE characters (
                            id BIGSERIAL PRIMARY KEY,
                            user_id BIGINT UNIQUE NOT NULL REFERENCES users(id),

    -- Прогрессия
                            level INT NOT NULL DEFAULT 1,
                            xp BIGINT NOT NULL DEFAULT 0,
                            total_xp_earned BIGINT NOT NULL DEFAULT 0,

    -- Бонусы (пересчитываются при level up)
                            luck_bonus FLOAT NOT NULL DEFAULT 0.0,
                            win_multiplier FLOAT NOT NULL DEFAULT 1.0,
                            energy_per_tap INT NOT NULL DEFAULT 1,
                            max_energy_bonus INT NOT NULL DEFAULT 0,
                            energy_regen_bonus FLOAT NOT NULL DEFAULT 1.0,

    -- Эволюция
                            evolution_stage INT NOT NULL DEFAULT 1,
                            skin_id TEXT,

    -- Метаданные
                            created_at TIMESTAMP DEFAULT NOW(),
                            updated_at TIMESTAMP DEFAULT NOW()
);

-- Индексы
CREATE INDEX idx_characters_user_id ON characters(user_id);
CREATE INDEX idx_characters_level ON characters(level);