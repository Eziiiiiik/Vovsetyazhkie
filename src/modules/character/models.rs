// src/modules/character/models.rs
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ========================================
// ОСНОВНЫЕ СТРУКТУРЫ
// ========================================

/// Полный профиль персонажа (хранится в БД)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Character {
    pub id: i64,
    pub user_id: i64,

    // Прогрессия
    pub level: i32,
    pub xp: i64,
    pub total_xp_earned: i64,  // Всего XP за всё время (не сбрасывается)

    // Бонусы (пересчитываются при level up)
    pub luck_bonus: f64,           // 0.15 = +15% к шансам
    pub win_multiplier: f64,       // 1.3 = x1.3 к выигрышу
    pub energy_per_tap: i32,       // +8 энергии за тап
    pub max_energy_bonus: i32,     // +500 к макс. энергии
    pub energy_regen_bonus: f64,   // 1.2 = +20% к скорости регенерации

    // Эволюция
    pub evolution_stage: i32,      // 1-5 (визуальная стадия)
    pub skin_id: Option<String>,   // Текущий скин

    // Метаданные
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

/// Публичный профиль персонажа (для клиента)
#[derive(Debug, Clone, Serialize)]
pub struct CharacterProfile {
    pub level: i32,
    pub xp: i64,
    pub xp_to_next_level: i64,
    pub xp_progress_percent: f64,  // 0.0 - 100.0 (для прогресс-бара)

    // Бонусы
    pub luck_bonus: f64,
    pub win_multiplier: f64,
    pub energy_per_tap: i32,
    pub max_energy_bonus: i32,
    pub energy_regen_bonus: f64,

    // Эволюция
    pub evolution_stage: i32,
    pub evolution_name: String,
    pub skin_id: Option<String>,

    // Навыки
    pub unlocked_skills: Vec<SkillInfo>,
    pub next_skill: Option<SkillInfo>,  // Следующий навык (для мотивации)

    // Статистика
    pub total_xp_earned: i64,
}

// ========================================
// НАВЫКИ
// ========================================

/// Навык персонажа (пассивная способность)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: String,                // "first_chance", "energizer", etc.
    pub name: String,              // "Первый шанс"
    pub description: String,       // "Первый спин дня: x2 выигрыш"
    pub icon: String,              // "🎯"
    pub unlock_level: i32,         // На каком уровне разблокируется
    pub skill_type: SkillType,     // Тип навыка
    pub value: f64,                // Значение эффекта
}

/// Тип навыка
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SkillType {
    SpinBonus,         // Бонус к спинам
    TapBonus,          // Бонус к тапам
    EnergyBonus,       // Бонус к энергии
    LuckBonus,         // Бонус к удаче
    MultiplierBonus,   // Бонус к множителю
    DailyBonus,        // Ежедневный бонус
    Special,           // Особый навык
}

/// Информация о навыке (для клиента)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub is_unlocked: bool,
    pub unlock_level: i32,
}

// ========================================
// ЭВОЛЮЦИЯ
// ========================================

/// Стадия эволюции персонажа
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionStage {
    pub stage: i32,
    pub name: String,              // "Новичок", "Ученик", "Мастер"...
    pub min_level: i32,
    pub icon: String,              // "🥚", "🐣", "🐥", "🦅", "🐉"
    pub description: String,
}

// ========================================
// ЗАПРОСЫ И ОТВЕТЫ
// ========================================

/// Запрос на ускоренную прокачку (за монеты)
#[derive(Debug, Deserialize)]
pub struct BoostXpRequest {
    pub boost_type: BoostType,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoostType {
    SmallBook,    // +500 XP за 200 монет
    BigBook,      // +2500 XP за 800 монет
    MegaBook,     // +10000 XP за 2500 монет
}

/// Ответ на прокачку
#[derive(Debug, Serialize)]
pub struct XpBoostResponse {
    pub xp_gained: i64,
    pub new_xp: i64,
    pub new_level: i32,
    pub level_up: bool,
    pub level_up_details: Option<LevelUpDetails>,
}

/// Детали level up (для красивой анимации на клиенте)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelUpDetails {
    pub old_level: i32,
    pub new_level: i32,
    pub new_luck_bonus: f64,
    pub new_win_multiplier: f64,
    pub new_energy_per_tap: i32,
    pub unlocked_skills: Vec<SkillInfo>,
    pub evolution_changed: bool,
    pub new_evolution: Option<EvolutionStage>,
}

/// Результат ежедневного бонуса
#[derive(Debug, Serialize)]
pub struct DailyBonusResponse {
    pub xp_gained: i64,
    pub coins_gained: i64,
    pub energy_gained: i64,
    pub streak_days: i32,
    pub level_up: Option<LevelUpDetails>,
}