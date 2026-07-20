// src/modules/user/repository.rs
use sqlx::{PgPool, Postgres, Transaction};
use super::models::{User, TelegramUser};

pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Найти пользователя по telegram_id
    pub async fn find_by_telegram_id(&self, telegram_id: i64) -> Result<Option<User>, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
            SELECT * FROM users
            WHERE telegram_id = $1
            "#
        )
            .bind(telegram_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(user)
    }

    /// Создать нового пользователя
    pub async fn create(&self, tg_user: &TelegramUser) -> Result<User, sqlx::Error> {
        let user = sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (telegram_id, username, first_name)
            VALUES ($1, $2, $3)
            RETURNING *
            "#
        )
            .bind(tg_user.id)
            .bind(&tg_user.username)
            .bind(&tg_user.first_name)
            .fetch_one(&self.pool)
            .await?;

        Ok(user)
    }

    /// 🚨 КРИТИЧНО: Обновить баланс через ТРАНЗАКЦИЮ
    ///
    /// Почему транзакция? Представь: игрок делает спин.
    /// Мы должны: 1) списать ставку 2) начислить выигрыш
    /// Если между этими операциями сервер упадет — деньги пропадут!
    /// Транзакция гарантирует: либо всё выполнится, либо ничего.
    pub async fn update_balance(
        &self,
        user_id: i64,
        coins_delta: i64,   // может быть отрицательным (списание)
        energy_delta: i64,  // может быть отрицательным
    ) -> Result<User, sqlx::Error> {
        // Начинаем транзакцию
        let mut tx = self.pool.begin().await?;

        // Обновляем баланс
        // ВАЖНО: используем balance_coins + $2, а не просто $2
        // Это атомарная операция — БД сама разберется с конкурентным доступом
        sqlx::query(
            r#"
            UPDATE users
            SET
                balance_coins = GREATEST(0, balance_coins + $2),
                balance_energy = LEAST(max_energy, GREATEST(0, balance_energy + $3)),
                last_active = NOW()
            WHERE id = $1
            "#
        )
            .bind(user_id)
            .bind(coins_delta)
            .bind(energy_delta)
            .execute(&mut *tx)
            .await?;

        // Достаем обновленного пользователя
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = $1"
        )
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;

        // Коммитим транзакцию (если всё ок)
        tx.commit().await?;

        Ok(user)
    }

    /// Добавить опыт и проверить level up
    /// Возвращает Some(LevelUpResult) если был level up, None если нет
    pub async fn add_xp(
        &self,
        user_id: i64,
        xp_amount: i64,
    ) -> Result<(User, Option<i32>), sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        // 1. Добавляем XP
        sqlx::query(
            r#"
            UPDATE users
            SET character_xp = character_xp + $2,
                last_active = NOW()
            WHERE id = $1
            "#
        )
            .bind(user_id)
            .bind(xp_amount)
            .execute(&mut *tx)
            .await?;

        // 2. Достаем обновленного пользователя
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = $1"
        )
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;

        // 3. Проверяем, был ли level up
        let xp_needed = Self::xp_for_level(user.character_level + 1);
        let new_level = if user.character_xp >= xp_needed {
            Some(user.character_level + 1)
        } else {
            None
        };

        tx.commit().await?;

        Ok((user, new_level))
    }

    /// Обновить уровень и бонусы персонажа (вызывается после level up)
    pub async fn level_up(&self, user_id: i64, new_level: i32) -> Result<User, sqlx::Error> {
        // Считаем новые бонусы
        let luck_bonus = Self::calculate_luck_bonus(new_level);
        let multiplier = Self::calculate_multiplier(new_level);
        let energy_per_tap = Self::calculate_energy_per_tap(new_level);

        let user = sqlx::query_as::<_, User>(
            r#"
            UPDATE users
            SET
                character_level = $2,
                character_luck_bonus = $3,
                character_multiplier = $4,
                energy_per_tap = $5,
                last_active = NOW()
            WHERE id = $1
            RETURNING *
            "#
        )
            .bind(user_id)
            .bind(new_level)
            .bind(luck_bonus)
            .bind(multiplier)
            .bind(energy_per_tap)
            .fetch_one(&self.pool)
            .await?;

        Ok(user)
    }

    /// Обновить время последней регенерации энергии
    pub async fn update_energy_regen_time(&self, user_id: i64) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE users SET last_energy_regen = NOW() WHERE id = $1"
        )
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    // ===== Вспомогательные методы (чистая математика) =====

    /// Сколько XP нужно для следующего уровня
    pub fn xp_for_level(level: i32) -> i64 {
        // Формула: каждое следующее уровень требует больше XP
        // Уровень 2: 100 XP, Уровень 3: 250 XP, Уровень 10: ~10000 XP
        (100.0 * (level as f64).powf(1.5)) as i64
    }

    /// Бонус удачи от уровня
    pub fn calculate_luck_bonus(level: i32) -> f64 {
        // +1% за каждый уровень, максимум +50%
        (level as f64 * 0.01).min(0.5)
    }

    /// Множитель выигрыша от уровня
    pub fn calculate_multiplier(level: i32) -> f64 {
        // x1.0 на 1 уровне, +0.02 за уровень, максимум x2.0
        (1.0 + (level as f64 * 0.02)).min(2.0)
    }

    /// Энергия за тап от уровня
    pub fn calculate_energy_per_tap(level: i32) -> i32 {
        // 1 на 1 уровне, +1 за каждые 5 уровней, максимум 10
        (1 + level / 5).min(10)
    }
}