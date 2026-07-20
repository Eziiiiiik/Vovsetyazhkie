-- Таблица пользователей
CREATE TABLE users (
                       id BIGSERIAL PRIMARY KEY,
                       telegram_id BIGINT UNIQUE NOT NULL,
                       username TEXT,
                       balance_coins BIGINT DEFAULT 0,
                       balance_energy BIGINT DEFAULT 1000,
                       max_energy BIGINT DEFAULT 1000,
                       energy_per_tap INT DEFAULT 1,

    -- Прокачка персонажа
                       character_level INT DEFAULT 1,
                       character_xp BIGINT DEFAULT 0,
                       character_luck_bonus FLOAT DEFAULT 0.0,
                       character_multiplier FLOAT DEFAULT 1.0,

                       created_at TIMESTAMP DEFAULT NOW(),
                       last_active TIMESTAMP DEFAULT NOW()
);

-- Таблица спинов
CREATE TABLE spins (
                       id BIGSERIAL PRIMARY KEY,
                       user_id BIGINT REFERENCES users(id),
                       spin_type TEXT NOT NULL,
                       bet_amount BIGINT NOT NULL,
                       win_amount BIGINT NOT NULL,
                       symbols JSONB NOT NULL,
                       is_jackpot BOOLEAN DEFAULT FALSE,
                       created_at TIMESTAMP DEFAULT NOW()
);

-- Индексы для быстрого поиска
CREATE INDEX idx_users_telegram_id ON users(telegram_id);
CREATE INDEX idx_spins_user_id ON spins(user_id);
CREATE INDEX idx_spins_created_at ON spins(created_at);