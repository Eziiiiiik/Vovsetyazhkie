// src/modules/character/service.rs
use sqlx::PgPool;
use std::sync::Arc;
use super::config::CharacterConfig;
use super::models::*;
use super::repository::CharacterRepository;

#[derive(Clone)]
pub struct CharacterService {
    repository: Arc<CharacterRepository>,
}

impl CharacterService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            repository: Arc::new(CharacterRepository::new(pool)),
        }
    }

    /// Получить или создать персонажа
    pub async fn get_or_create(&self, user_id: i64) -> Result<Character, anyhow::Error> {
        if let Some(character) = self.repository.find_by_user_id(user_id).await? {
            return Ok(character);
        }

        let character = self.repository.create(user_id).await?;
        tracing::info!("Created new character for user_id={}", user_id);
        Ok(character)
    }

    /// 📊 Получить полный профиль персонажа (для клиента)
    pub async fn get_profile(&self, user_id: i64) -> Result<CharacterProfile, anyhow::Error> {
        let character = self.get_or_create(user_id).await?;

        let xp_to_next = CharacterConfig::xp_for_level(character.level + 1);
        let xp_progress = if xp_to_next > 0 {
            (character.xp as f64 / xp_to_next as f64) * 100.0
        } else {
            100.0
        };

        let evolution = CharacterConfig::get_evolution_for_level(character.level);

        // Собираем информацию о навыках
        let all_skills = CharacterConfig::get_all_skills();
        let unlocked_skills: Vec<SkillInfo> = all_skills
            .iter()
            .filter(|s| character.level >= s.unlock_level)
            .map(|s| SkillInfo {
                id: s.id.clone(),
                name: s.name.clone(),
                description: s.description.clone(),
                icon: s.icon.clone(),
                is_unlocked: true,
                unlock_level: s.unlock_level,
            })
            .collect();

        let next_skill = CharacterConfig::get_next_skill(character.level).map(|s| SkillInfo {
            id: s.id.clone(),
            name: s.name.clone(),
            description: s.description.clone(),
            icon: s.icon.clone(),
            is_unlocked: false,
            unlock_level: s.unlock_level,
        });

        Ok(CharacterProfile {
            level: character.level,
            xp: character.xp,
            xp_to_next_level: xp_to_next,
            xp_progress_percent: xp_progress.min(100.0),
            luck_bonus: character.luck_bonus,
            win_multiplier: character.win_multiplier,
            energy_per_tap: character.energy_per_tap,
            max_energy_bonus: character.max_energy_bonus,
            energy_regen_bonus: character.energy_regen_bonus,
            evolution_stage: character.evolution_stage,
            evolution_name: evolution.name,
            skin_id: character.skin_id,
            unlocked_skills,
            next_skill,
            total_xp_earned: character.total_xp_earned,
        })
    }

    /// 🎮 Добавить XP и обработать level up (основной метод!)
    ///
    /// Вызывается из модулей game и tap после каждого действия.
    /// Автоматически проверяет level up и обновляет бонусы.
    pub async fn add_xp(
        &self,
        user_id: i64,
        base_xp: i64,
    ) -> Result<Option<LevelUpDetails>, anyhow::Error> {
        // 1. Получаем персонажа
        let character = self.get_or_create(user_id).await?;

        // 2. Применяем бонусы от навыков (например, "Двойной опыт")
        let xp_multiplier = self.get_xp_multiplier(&character);
        let actual_xp = (base_xp as f64 * xp_multiplier) as i64;

        // 3. Добавляем XP
        let (_character, did_level_up, new_level) =
            self.repository.add_xp(user_id, actual_xp).await?;

        // 4. Если был level up — обрабатываем
        if did_level_up {
            let details = self.process_level_up(user_id, character.level, new_level).await?;
            return Ok(Some(details));
        }

        Ok(None)
    }

    /// 🚀 Обработать level up (может быть несколько уровней сразу!)
    async fn process_level_up(
        &self,
        user_id: i64,
        old_level: i32,
        target_level: i32,
    ) -> Result<LevelUpDetails, anyhow::Error> {
        let old_evolution = CharacterConfig::get_evolution_for_level(old_level);
        let new_evolution = CharacterConfig::get_evolution_for_level(target_level);

        // Выполняем level up в БД
        let character = self.repository.perform_level_up(user_id, target_level).await?;

        // Собираем новые навыки
        let new_skills: Vec<SkillInfo> = CharacterConfig::get_all_skills()
            .into_iter()
            .filter(|s| s.unlock_level > old_level && s.unlock_level <= target_level)
            .map(|s| SkillInfo {
                id: s.id.clone(),
                name: s.name.clone(),
                description: s.description.clone(),
                icon: s.icon.clone(),
                is_unlocked: true,
                unlock_level: s.unlock_level,
            })
            .collect();

        let evolution_changed = old_evolution.stage != new_evolution.stage;

        tracing::info!(
            "User {} leveled up: {} → {} (evolution: {} → {})",
            user_id, old_level, target_level,
            old_evolution.name, new_evolution.name
        );

        Ok(LevelUpDetails {
            old_level,
            new_level: target_level,
            new_luck_bonus: character.luck_bonus,
            new_win_multiplier: character.win_multiplier,
            new_energy_per_tap: character.energy_per_tap,
            unlocked_skills: new_skills,
            evolution_changed,
            new_evolution: if evolution_changed { Some(new_evolution) } else { None },
        })
    }

    /// 💰 Ускоренная прокачка за монеты
    pub async fn boost_xp(
        &self,
        user_id: i64,
        boost_type: BoostType,
    ) -> Result<XpBoostResponse, anyhow::Error> {
        let (cost, xp_amount) = CharacterConfig::boost_cost(&boost_type);

        // 1. Списываем монеты
        let success = self.repository.spend_coins_for_xp(user_id, cost).await?;
        if !success {
            return Err(anyhow::anyhow!("Insufficient coins"));
        }

        // 2. Получаем текущего персонажа
        let character = self.get_or_create(user_id).await?;
        let old_level = character.level;

        // 3. Добавляем XP (с обработкой level up)
        let level_up_details = self.add_xp(user_id, xp_amount).await?;

        // 4. Получаем обновленного персонажа
        let updated = self.get_or_create(user_id).await?;

        Ok(XpBoostResponse {
            xp_gained: xp_amount,
            new_xp: updated.xp,
            new_level: updated.level,
            level_up: level_up_details.is_some(),
            level_up_details,
        })
    }

    /// 📅 Ежедневный бонус (вызывается при входе)
    pub async fn claim_daily_bonus(
        &self,
        user_id: i64,
    ) -> Result<DailyBonusResponse, anyhow::Error> {
        let character = self.get_or_create(user_id).await?;

        // Базовые бонусы за ежедневный вход
        let base_xp = 50;
        let base_coins = 100;
        let base_energy = 200;

        // Бонус за серию входов (streak) — упрощенно
        let streak_multiplier = 1.0; // В реальности считаем из БД

        let xp = (base_xp as f64 * streak_multiplier) as i64;
        let coins = (base_coins as f64 * streak_multiplier) as i64;
        let energy = (base_energy as f64 * streak_multiplier) as i64;

        // Добавляем XP
        let level_up = self.add_xp(user_id, xp).await?;

        Ok(DailyBonusResponse {
            xp_gained: xp,
            coins_gained: coins,
            energy_gained: energy,
            streak_days: 1, // Упрощенно
            level_up,
        })
    }

    // ========================================
    // ВСПОМОГАТЕЛЬНЫЕ МЕТОДЫ
    // ========================================

    /// Получить множитель XP от навыков
    fn get_xp_multiplier(&self, character: &Character) -> f64 {
        let skills = CharacterConfig::get_unlocked_skills(character.level);

        let mut multiplier = 1.0;

        for skill in skills {
            if skill.id == "double_xp" {
                multiplier += skill.value; // +0.5 = x1.5
            }
        }

        multiplier
    }

    /// Получить бонус удачи от навыков (для модуля game)
    pub fn get_skill_luck_bonus(&self, character: &Character) -> f64 {
        let skills = CharacterConfig::get_unlocked_skills(character.level);

        let mut bonus = 0.0;

        for skill in skills {
            match skill.skill_type {
                SkillType::LuckBonus => bonus += skill.value,
                _ => {}
            }
        }

        bonus
    }

    /// Проверить, есть ли у персонажа конкретный навык
    pub fn has_skill(&self, character: &Character, skill_id: &str) -> bool {
        let skills = CharacterConfig::get_unlocked_skills(character.level);
        skills.iter().any(|s| s.id == skill_id)
    }
}