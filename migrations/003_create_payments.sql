-- migrations/003_create_payments.sql

-- Таблица платежей
CREATE TABLE payments (
                          id BIGSERIAL PRIMARY KEY,
                          payment_id TEXT UNIQUE NOT NULL,
                          user_id BIGINT NOT NULL REFERENCES users(id),
                          telegram_id BIGINT NOT NULL,
                          payment_type TEXT NOT NULL,
                          amount_stars INT NOT NULL,
                          amount_coins BIGINT NOT NULL DEFAULT 0,
                          status TEXT NOT NULL DEFAULT 'pending',
                          telegram_charge_id TEXT,
                          telegram_payment_id TEXT,
                          created_at TIMESTAMP DEFAULT NOW(),
                          paid_at TIMESTAMP
);

-- Таблица аудита (для безопасности)
CREATE TABLE audit_log (
                           id BIGSERIAL PRIMARY KEY,
                           user_id BIGINT REFERENCES users(id),
                           action TEXT NOT NULL,
                           amount BIGINT,
                           currency TEXT,
                           metadata JSONB,
                           created_at TIMESTAMP DEFAULT NOW()
);

-- Индексы
CREATE INDEX idx_payments_payment_id ON payments(payment_id);
CREATE INDEX idx_payments_user_id ON payments(user_id);
CREATE INDEX idx_payments_status ON payments(status);
CREATE INDEX idx_audit_log_user_id ON audit_log(user_id);
CREATE INDEX idx_audit_log_created_at ON audit_log(created_at);