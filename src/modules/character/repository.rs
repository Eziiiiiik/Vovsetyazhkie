// src/modules/character/repository.rs
use sqlx::PgPool;
use super::models::Character;

pub struct CharacterRepository {
    pool: PgPool,
}

impl CharacterRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Найти персонажа по user_id
    pub async fn find_by_user_id(&self, user_id: i64) -> Result<Option<Character>, sqlx::Error> {
        let character = sqlx::query_as::<_, Character>(
            "SELECT * FROM characters WHERE user_id = $1"
        )
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(character)
    }

    /// Создать нового персонажа (при первом входе)
    pub async fn create(&self, user_id: i64) -> Result<Character, sqlx::Error> {
        let character = sqlx::query_as::<_, Character>(
            r#"
            INSERT INTO characters (user_id, level, xp, total_xp_earned, evolution_stage)
            VALUES ($1, 1, 0, 0, 1)
            RETURNING *
            "#
        )
            .bind(user_id)
            .fetch_one(&self.pool)
            .await?;

        Ok(character)
    }

    /// 🚨 Добавить XP и проверить level up (в транзакции!)
    ///
    /// Возвращает (обновленный персонаж, был ли level up, новый уровень)
    pub async fn add_xp(
        &self,
        user_id: i64,
        xp_amount: i64,
    ) -> Result<(Character, bool, i32), sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        // 1. Добавляем XP
        sqlx::query(
            r#"
            UPDATE characters
            SET
                xp = xp + $2,
                total_xp_earned = total_xp_earned + $2,
                updated_at = NOW()
            WHERE user_id = $1
            "#
        )
            .bind(user_id)
            .bind(xp_amount)
            .execute(&mut *tx)
            .await?;

        // 2. Достаем обновленного персонажа
        let character = sqlx::query_as::<_, Character>(
            "SELECT * FROM characters WHERE user_id = $1"
        )
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;

        // 3. Проверяем, был ли level up
        let xp_needed = super::config::CharacterConfig::xp_for_level(character.level + 1);
        let did_level_up = character.xp >= xp_needed;
        let new_level = if did_level_up {
            character.level + 1
        } else {
            character.level
        };

        tx.commit().await?;

        Ok((character, did_level_up, new_level))
    }

    /// 🚨 Выполнить level up (в транзакции!)
    ///
    /// Это отдельная операция, потому что level up может быть
    /// несколько уровней сразу (если игрок купил MegaBook)
    pub async fn perform_level_up(
        &self,
        user_id: i64,
        new_level: i32,
    ) -> Result<Character, sqlx::Error> {
        use super::config::CharacterConfig;

        let mut tx = self.pool.begin().await?;

        // Считаем новые бонусы
        let luck = CharacterConfig::luck_bonus(new_level);
        let mult = CharacterConfig::win_multiplier(new_level);
        let tap = CharacterConfig::energy_per_tap(new_level);
        let max_e = CharacterConfig::max_energy_bonus(new_level);
        let regen = CharacterConfig::energy_regen_bonus(new_level);
        let evo = CharacterConfig::get_evolution_for_level(new_level);

        // Обновляем персонажа
        let character = sqlx::query_as::<_, Character>(
            r#"
            UPDATE characters
            SET
                level = $2,
                xp = xp - $3,  -- Сбрасываем XP (переносим остаток)
                luck_bonus = $4,
                win_multiplier = $5,
                energy_per_tap = $6,
                max_energy_bonus = $7,
                energy_regen_bonus = $8,
                evolution_stage = $9,
                updated_at = NOW()
            WHERE user_id = $1
            RETURNING *
            "#
        )
            .bind(user_id)
            .bind(new_level)
            .bind(CharacterConfig::xp_for_level(new_level))
            .bind(luck)
            .bind(mult)
            .bind(tap)
            .bind(max_e)
            .bind(regen)
            .bind(evo.stage)
            .fetch_one(&mut *tx)
            .await?;

        // Обновляем max_energy в таблице users (синхронизация)
        sqlx::query(
            r#"
            UPDATE users
            SET max_energy = 1000 + $2
            WHERE id = $1
            "#
        )
            .bind(user_id)
            .bind(max_e)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;

        Ok(character)
    }

    /// Списать монеты за ускорение прокачки
    pub async fn spend_coins_for_xp(
        &self,
        user_id: i64,
        cost: i64,
    ) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE users
            SET balance_coins = balance_coins - $2
            WHERE id = $1 AND balance_coins >= $2
            "#
        )
            .bind(user_id)
            .bind(cost)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}