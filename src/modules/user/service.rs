// src/modules/user/service.rs
use chrono::Utc;
use sqlx::PgPool;
use std::sync::Arc;
use super::models::*;
use super::repository::UserRepository;

#[derive(Clone)]
pub struct UserService {
    repository: Arc<UserRepository>,
}

impl UserService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            repository: Arc::new(UserRepository::new(pool)),
        }
    }

    /// Получить или создать пользователя (при первом входе)
    /// Это называется "upsert" — update или insert
    pub async fn get_or_create_user(
        &self,
        tg_user: &TelegramUser,
    ) -> Result<User, anyhow::Error> {
        // Пытаемся найти
        if let Some(user) = self.repository.find_by_telegram_id(tg_user.id).await? {
            return Ok(user);
        }

        // Создаем нового
        let user = self.repository.create(tg_user).await?;
        tracing::info!("Created new user: telegram_id={}", tg_user.id);
        Ok(user)
    }

    /// Получить пользователя по ID
    pub async fn get_user(&self, user_id: i64) -> Result<User, anyhow::Error> {
        // Здесь нужно добавить метод find_by_id в репозиторий
        // Но для простоты пока используем telegram_id
        // В реальности нужно добавить: repository.find_by_id(user_id)
        todo!("Добавить find_by_id в репозиторий")
    }

    /// Получить публичный профиль пользователя
    /// ⚡ ВАЖНО: здесь мы делаем ленивую регенерацию энергии!
    pub async fn get_profile(
        &self,
        telegram_id: i64,
    ) -> Result<UserProfile, anyhow::Error> {
        let mut user = self.repository.find_by_telegram_id(telegram_id).await?
            .ok_or_else(|| anyhow::anyhow!("User not found"))?;

        // 🧠 ЛЕНИВАЯ РЕГЕНЕРАЦИЯ ЭНЕРГИИ
        // Мы НЕ запускаем фоновую задачу, которая каждую минуту добавляет энергию.
        // Вместо этого мы считаем: сколько времени прошло с last_energy_regen,
        // и добавляем энергию ПРЯМО СЕЙЧАС, при запросе профиля.
        user = self.regen_energy(user).await?;

        let xp_to_next = UserRepository::xp_for_level(user.character_level + 1);

        Ok(UserProfile {
            telegram_id: user.telegram_id,
            username: user.username,
            first_name: user.first_name,
            balance_coins: user.balance_coins,
            balance_energy: user.balance_energy,
            max_energy: user.max_energy,
            energy_per_tap: user.energy_per_tap,
            character_level: user.character_level,
            character_xp: user.character_xp,
            xp_to_next_level: xp_to_next,
            character_luck_bonus: user.character_luck_bonus,
            character_multiplier: user.character_multiplier,
        })
    }

    /// 🧠 ЛЕНИВАЯ РЕГЕНЕРАЦИЯ ЭНЕРГИИ
    ///
    /// Как это работает:
    /// 1. Игрок был оффлайн 2 часа
    /// 2. Заходит в игру, запрашивает профиль
    /// 3. Мы смотрим: last_energy_regen был 2 часа назад
    /// 4. Считаем: 2 часа * 60 минут * 1 ед/мин = 120 энергии
    /// 5. Добавляем 120 энергии (но не больше max_energy)
    /// 6. Обновляем last_energy_regen = NOW
    ///
    /// Почему это гениально:
    /// - Не нужны фоновые задачи (cron jobs)
    /// - Не нагружаем БД, когда игрок оффлайн
    /// - Работает даже если сервер перезагружался
    async fn regen_energy(&self, mut user: User) -> Result<User, anyhow::Error> {
        let now = Utc::now().naive_utc();
        let elapsed = now.signed_duration_since(user.last_energy_regen);
        let elapsed_minutes = elapsed.num_minutes();

        // Если прошло меньше минуты — ничего не делаем
        if elapsed_minutes < 1 {
            return Ok(user);
        }

        // Если энергия уже на максимуме — только обновляем время
        if user.balance_energy >= user.max_energy {
            self.repository.update_energy_regen_time(user.id).await?;
            user.last_energy_regen = now;
            return Ok(user);
        }

        // Считаем, сколько энергии добавить
        let energy_to_add = elapsed_minutes * user.energy_regen_rate as i64;
        let new_energy = (user.balance_energy + energy_to_add).min(user.max_energy as i64);
        let energy_delta = new_energy - user.balance_energy;

        // Обновляем в БД
        if energy_delta > 0 {
            user = self.repository.update_balance(user.id, 0, energy_delta).await?;
            self.repository.update_energy_regen_time(user.id).await?;
            user.last_energy_regen = now;
        }

        Ok(user)
    }

    /// Обновить баланс (вызывается из game/tap модулей)
    pub async fn update_balance(
        &self,
        user_id: i64,
        coins_delta: i64,
        energy_delta: i64,
    ) -> Result<User, anyhow::Error> {
        let user = self.repository.update_balance(user_id, coins_delta, energy_delta).await?;
        Ok(user)
    }

    /// 🎮 Добавить XP и обработать level up
    pub async fn add_xp_and_check_level_up(
        &self,
        user_id: i64,
        xp_amount: i64,
    ) -> Result<(User, Option<LevelUpResult>), anyhow::Error> {
        let (mut user, new_level) = self.repository.add_xp(user_id, xp_amount).await?;

        // Если был level up — обновляем бонусы
        if let Some(level) = new_level {
            user = self.repository.level_up(user_id, level).await?;

            // Собираем информацию о разблокированных навыках
            let unlocked_skills = self.get_unlocked_skills(level);

            tracing::info!(
                "User {} leveled up to {}! Luck: {:.2}, Mult: {:.2}",
                user_id, level, user.character_luck_bonus, user.character_multiplier
            );

            let result = LevelUpResult {
                new_level: level,
                new_luck_bonus: user.character_luck_bonus,
                new_multiplier: user.character_multiplier,
                unlocked_skills,
            };

            Ok((user, Some(result)))
        } else {
            Ok((user, None))
        }
    }

    /// Получить список разблокированных навыков для уровня
    fn get_unlocked_skills(&self, level: i32) -> Vec<String> {
        let mut skills = Vec::new();

        if level >= 5 {
            skills.push("first_chance".to_string());      // x2 первый спин дня
        }
        if level >= 10 {
            skills.push("energizer".to_string());         // +20% к регенерации
        }
        if level >= 15 {
            skills.push("star_magic".to_string());        // +10% к звёздным спинам
        }
        if level >= 20 {
            skills.push("jackpot_hunter".to_string());    // +5% шанс джекпота
        }
        if level >= 30 {
            skills.push("legend".to_string());            // все выигрыши x2
        }

        skills
    }
}