// src/modules/character/config.rs
use super::models::*;

/// Конфигурация системы персонажа
pub struct CharacterConfig;

impl CharacterConfig {
    // ========================================
    // ПРОГРЕССИЯ УРОВНЕЙ
    // ========================================

    /// Сколько XP нужно для достижения уровня
    ///
    /// Формула: base * level^exponent
    /// Это дает плавное замедление прокачки:
    /// - Уровень 2: 100 XP (5 минут игры)
    /// - Уровень 10: ~3,162 XP (2-3 часа)
    /// - Уровень 20: ~12,649 XP (1-2 дня)
    /// - Уровень 30: ~31,622 XP (3-5 дней)
    /// - Уровень 50: ~100,000 XP (2-3 недели)
    pub fn xp_for_level(level: i32) -> i64 {
        if level <= 1 {
            return 0;
        }
        let base = 100.0;
        let exponent = 1.5;
        (base * (level as f64).powf(exponent)) as i64
    }

    /// Суммарное XP от уровня 1 до N
    pub fn total_xp_for_level(level: i32) -> i64 {
        (2..=level).map(|l| Self::xp_for_level(l)).sum()
    }

    // ========================================
    // БОНУСЫ ЗА УРОВЕНЬ
    // ========================================

    /// Бонус удачи: +1% за уровень, максимум +50%
    ///
    /// Почему именно так:
    /// - На уровне 1: +0% (базовые шансы)
    /// - На уровне 10: +10% (заметно, но не сломано)
    /// - На уровне 30: +30% (ощутимое преимущество)
    /// - На уровне 50: +50% (кап, чтобы не сломать экономику)
    pub fn luck_bonus(level: i32) -> f64 {
        let bonus = (level - 1) as f64 * 0.01;
        bonus.min(0.50) // Кап: +50%
    }

    /// Множитель выигрыша: +2% за уровень, максимум x2.0
    ///
    /// Это влияет на ВЫИГРЫШ, а не на шансы.
    /// То есть игрок выигрывает ЧАЩЕ (удача) и БОЛЬШЕ (множитель).
    pub fn win_multiplier(level: i32) -> f64 {
        let mult = 1.0 + (level - 1) as f64 * 0.02;
        mult.min(2.0) // Кап: x2.0
    }

    /// Энергия за тап: +1 за каждые 5 уровней, максимум +10
    ///
    /// Это делает тапалку быстрее с прокачкой:
    /// - Уровень 1-4: 1 энергия/тап
    /// - Уровень 5-9: 2 энергии/тап
    /// - Уровень 10-14: 3 энергии/тап
    /// - Уровень 50: 10 энергий/тап
    pub fn energy_per_tap(level: i32) -> i32 {
        let bonus = 1 + (level - 1) / 5;
        bonus.min(10) // Кап: 10
    }

    /// Бонус к максимальной энергии: +50 за каждые 5 уровней
    pub fn max_energy_bonus(level: i32) -> i32 {
        let bonus = ((level - 1) / 5) * 50;
        bonus.min(1000) // Кап: +1000
    }

    /// Бонус к скорости регенерации: +5% за каждые 5 уровней
    pub fn energy_regen_bonus(level: i32) -> f64 {
        let bonus = 1.0 + ((level - 1) / 5) as f64 * 0.05;
        bonus.min(1.50) // Кап: +50%
    }

    // ========================================
    // ЭВОЛЮЦИЯ ПЕРСОНАЖА
    // ========================================

    /// Стадии эволюции (как покемон!)
    ///
    /// Каждые 10 уровней персонаж визуально меняется.
    /// Это дает игроку ощущение прогресса и "вау-эффект".
    pub fn get_evolution_stages() -> Vec<EvolutionStage> {
        vec![
            EvolutionStage {
                stage: 1,
                name: "Яйцо".to_string(),
                min_level: 1,
                icon: "🥚".to_string(),
                description: "Твой персонаж только зарождается...".to_string(),
            },
            EvolutionStage {
                stage: 2,
                name: "Малыш".to_string(),
                min_level: 5,
                icon: "🐣".to_string(),
                description: "Первые шаги в мире удачи!".to_string(),
            },
            EvolutionStage {
                stage: 3,
                name: "Ученик".to_string(),
                min_level: 10,
                icon: "🐥".to_string(),
                description: "Персонаж набирает силу и опыт.".to_string(),
            },
            EvolutionStage {
                stage: 4,
                name: "Воин".to_string(),
                min_level: 20,
                icon: "🦅".to_string(),
                description: "Мощный и быстрый охотник за удачей!".to_string(),
            },
            EvolutionStage {
                stage: 5,
                name: "Легенда".to_string(),
                min_level: 35,
                icon: "🐉".to_string(),
                description: "Легендарный персонаж! Удача на твоей стороне.".to_string(),
            },
        ]
    }

    /// Получить текущую стадию эволюции для уровня
    pub fn get_evolution_for_level(level: i32) -> EvolutionStage {
        let stages = Self::get_evolution_stages();
        stages
            .into_iter()
            .filter(|s| level >= s.min_level)
            .last()
            .unwrap_or_else(|| EvolutionStage {
                stage: 1,
                name: "Яйцо".to_string(),
                min_level: 1,
                icon: "🥚".to_string(),
                description: "Твой персонаж только зарождается...".to_string(),
            })
    }

    // ========================================
    // НАВЫКИ
    // ========================================

    /// Все навыки в игре
    ///
    /// Каждый навык разблокируется на определенном уровне.
    /// Навыки дают пассивные бонусы, которые работают автоматически.
    pub fn get_all_skills() -> Vec<Skill> {
        vec![
            Skill {
                id: "first_chance".to_string(),
                name: "Первый шанс".to_string(),
                description: "Первый спин дня: x2 к выигрышу".to_string(),
                icon: "🎯".to_string(),
                unlock_level: 3,
                skill_type: SkillType::DailyBonus,
                value: 2.0,
            },
            Skill {
                id: "energizer".to_string(),
                name: "Энергетик".to_string(),
                description: "+20% к скорости восстановления энергии".to_string(),
                icon: "⚡".to_string(),
                unlock_level: 5,
                skill_type: SkillType::EnergyBonus,
                value: 0.20,
            },
            Skill {
                id: "lucky_tap".to_string(),
                name: "Счастливый тап".to_string(),
                description: "Каждый 100-й тап дает x5 энергии".to_string(),
                icon: "🍀".to_string(),
                unlock_level: 8,
                skill_type: SkillType::TapBonus,
                value: 5.0,
            },
            Skill {
                id: "star_magic".to_string(),
                name: "Звёздная магия".to_string(),
                description: "+10% к шансам в звёздных спинах".to_string(),
                icon: "✨".to_string(),
                unlock_level: 12,
                skill_type: SkillType::SpinBonus,
                value: 0.10,
            },
            Skill {
                id: "combo_master".to_string(),
                name: "Мастер комбо".to_string(),
                description: "3 выигрыша подряд: x3 к последнему".to_string(),
                icon: "🔥".to_string(),
                unlock_level: 15,
                skill_type: SkillType::SpinBonus,
                value: 3.0,
            },
            Skill {
                id: "iron_will".to_string(),
                name: "Железная воля".to_string(),
                description: "После 5 проигрышей: следующий спин x2".to_string(),
                icon: "🛡️".to_string(),
                unlock_level: 18,
                skill_type: SkillType::SpinBonus,
                value: 2.0,
            },
            Skill {
                id: "jackpot_hunter".to_string(),
                name: "Охотник за джекпотом".to_string(),
                description: "+5% к шансу джекпота".to_string(),
                icon: "💎".to_string(),
                unlock_level: 22,
                skill_type: SkillType::LuckBonus,
                value: 0.05,
            },
            Skill {
                id: "energy_overflow".to_string(),
                name: "Переполнение энергии".to_string(),
                description: "Энергия может превышать максимум на 20%".to_string(),
                icon: "🔋".to_string(),
                unlock_level: 25,
                skill_type: SkillType::EnergyBonus,
                value: 0.20,
            },
            Skill {
                id: "double_xp".to_string(),
                name: "Двойной опыт".to_string(),
                description: "+50% к получаемому XP".to_string(),
                icon: "📚".to_string(),
                unlock_level: 30,
                skill_type: SkillType::Special,
                value: 0.50,
            },
            Skill {
                id: "legend".to_string(),
                name: "Легенда".to_string(),
                description: "Все выигрыши x1.5 (叠加 с множителем)".to_string(),
                icon: "👑".to_string(),
                unlock_level: 40,
                skill_type: SkillType::MultiplierBonus,
                value: 1.5,
            },
        ]
    }

    /// Получить навыки, разблокированные на данном уровне
    pub fn get_unlocked_skills(level: i32) -> Vec<Skill> {
        Self::get_all_skills()
            .into_iter()
            .filter(|s| level >= s.unlock_level)
            .collect()
    }

    /// Получить следующий навык (для мотивации)
    pub fn get_next_skill(level: i32) -> Option<Skill> {
        Self::get_all_skills()
            .into_iter()
            .find(|s| s.unlock_level > level)
    }

    // ========================================
    // ЦЕНЫ НА УСКОРЕНИЕ ПРОКАЧКИ
    // ========================================

    /// Стоимость ускорения прокачки (в монетах)
    pub fn boost_cost(boost_type: &BoostType) -> (i64, i64) {
        // Возвращает (стоимость в монетах, количество XP)
        match boost_type {
            BoostType::SmallBook => (200, 500),
            BoostType::BigBook => (800, 2500),
            BoostType::MegaBook => (2500, 10000),
        }
    }
}