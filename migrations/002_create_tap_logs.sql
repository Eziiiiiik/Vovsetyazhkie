-- migrations/002_create_tap_logs.sql

CREATE TABLE tap_logs (
                          id BIGSERIAL PRIMARY KEY,
                          user_id BIGINT NOT NULL REFERENCES users(id),
                          taps_count INT NOT NULL,
                          energy_gained BIGINT NOT NULL,
                          session_duration_ms BIGINT NOT NULL,
                          taps_per_second FLOAT NOT NULL,
                          created_at TIMESTAMP DEFAULT NOW()
);

-- Индексы для быстрого поиска
CREATE INDEX idx_tap_logs_user_id ON tap_logs(user_id);
CREATE INDEX idx_tap_logs_created_at ON tap_logs(created_at);