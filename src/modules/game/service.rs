// src/modules/game/service.rs
use rand::Rng;
use sqlx::PgPool;
use super::models::*;
use super::repository::GameRepository;
use crate::modules::user::service::UserService;
use crate::modules::character::service::CharacterService; // <-- Добавили импорт

#[derive(Clone)] // <-- Теперь это единственная структура GameService
pub struct GameService {
    repository: GameRepository,
    user_service: UserService,
    character_service: CharacterService, // <-- 3-й параметр
}

impl GameService {
    pub fn new(
        pool: PgPool,
        user_service: UserService,
        character_service: CharacterService, // <-- 3-й параметр
    ) -> Self {
        Self {
            repository: GameRepository::new(pool),
            user_service,
            character_service,
        }
    }

    pub async fn process_spin(
        &self,
        user_id: i64,
        request: SpinRequest,
    ) -> Result<SpinResponse, anyhow::Error> {
        // 1. Получаем пользователя
        let user = self.user_service.get_user(user_id).await?;

        // 2. Проверяем баланс
        match request.spin_type {
            SpinType::Normal => {
                if user.balance_energy < request.bet_amount {
                    return Err(anyhow::anyhow!("Insufficient energy"));
                }
            }
            SpinType::Star => {
                // Для звёздных спинов проверяем монеты (или Stars, в зависимости от логики)
                if user.balance_coins < request.bet_amount {
                    return Err(anyhow::anyhow!("Insufficient coins for star spin"));
                }
            }
        }

        // 3. Генерируем результат спина
        let spin_result = self.calculate_spin(&user, &request)?;

        // 4. Обновляем баланс пользователя
        let (new_coins, new_energy) = match request.spin_type {
            SpinType::Normal => (
                user.balance_coins + spin_result.win_amount,
                user.balance_energy - request.bet_amount,
            ),
            SpinType::Star => (
                user.balance_coins - request.bet_amount + spin_result.win_amount,
                user.balance_energy, // Энергия не тратится на звездные спины
            ),
        };

        self.user_service.update_balance(user_id, new_coins, new_energy).await?;

        // 5. Сохраняем спин в историю
        self.repository.save_spin(
            user_id,
            &request.spin_type,
            request.bet_amount,
            spin_result.win_amount,
            &spin_result.symbols,
            spin_result.is_jackpot,
        ).await?;

        // 6. Добавляем XP через character_service
        let level_up = self.character_service.add_xp(user_id, spin_result.xp_gained).await?;

        Ok(SpinResponse {
            symbols: spin_result.symbols,
            win_amount: spin_result.win_amount,
            is_jackpot: spin_result.is_jackpot,
            new_balance: if request.spin_type == SpinType::Normal { new_energy } else { new_coins },
            xp_gained: spin_result.xp_gained,
            level_up,
        })
    }

    fn calculate_spin(
        &self,
        user: &crate::modules::user::models::User,
        request: &SpinRequest,
    ) -> Result<SpinResult, anyhow::Error> {
        // Базовые шансы (зависят от типа спина)
        let base_chances = match request.spin_type {
            SpinType::Normal => vec![
                ("🍒".to_string(), 0.05),
                ("🍋".to_string(), 0.03),
                ("🔔".to_string(), 0.01),
                ("⭐".to_string(), 0.001),
                ("💎".to_string(), 0.0001),
            ],
            SpinType::Star => vec![
                ("🍒".to_string(), 0.08),
                ("🍋".to_string(), 0.05),
                ("🔔".to_string(), 0.02),
                ("⭐".to_string(), 0.005),
                ("💎".to_string(), 0.0005),
            ],
        };

        // Применяем бонус удачи от персонажа
        let adjusted_chances: Vec<(String, f64)> = base_chances
            .into_iter()
            .map(|(symbol, chance)| {
                let adjusted = chance * (1.0 + user.character_luck_bonus);
                (symbol, adjusted)
            })
            .collect();

        // Генерируем 3 символа
        let symbols = self.generate_symbols(&adjusted_chances)?;

        // Проверяем выигрышную комбинацию
        let (win_multiplier, is_jackpot) = self.check_win(&symbols);

        // Применяем множитель от персонажа
        let base_win = request.bet_amount * win_multiplier;
        let final_win = (base_win as f64 * user.character_multiplier) as i64;

        // XP за спин
        let xp_gained = match request.spin_type {
            SpinType::Normal => 10,
            SpinType::Star => 25,
        };

        Ok(SpinResult {
            symbols,
            win_amount: final_win,
            is_jackpot,
            xp_gained,
        })
    }

    fn generate_symbols(&self, chances: &[(String, f64)]) -> Result<Vec<String>, anyhow::Error> {
        let mut rng = rand::thread_rng();
        let mut symbols = Vec::with_capacity(3);

        for _ in 0..3 {
            let random_value: f64 = rng.gen();
            let mut cumulative = 0.0;

            for (symbol, chance) in chances {
                cumulative += chance;
                if random_value <= cumulative {
                    symbols.push(symbol.clone());
                    break;
                }
            }

            // Если не выпал ни один символ (из-за округлений), берем первый
            if symbols.len() < 3 {
                symbols.push(chances[0].0.clone());
            }
        }

        Ok(symbols)
    }

    fn check_win(&self, symbols: &[String]) -> (i64, bool) {
        if symbols.len() != 3 {
            return (0, false);
        }

        // Все три символа одинаковые
        if symbols[0] == symbols[1] && symbols[1] == symbols[2] {
            let multiplier = match symbols[0].as_str() {
                "🍒" => 2,
                "🍋" => 5,
                "🔔" => 10,
                "⭐" => 50,
                "💎" => 200,
                _ => 0,
            };

            let is_jackpot = symbols[0] == "💎";
            return (multiplier, is_jackpot);
        }

        // Два одинаковых символа
        if symbols[0] == symbols[1] || symbols[1] == symbols[2] || symbols[0] == symbols[2] {
            return (1, false); // Минимальный выигрыш
        }

        (0, false) // Нет выигрыша
    }
}

#[derive(Clone)]
struct SpinResult {
    symbols: Vec<String>,
    win_amount: i64,
    is_jackpot: bool,
    xp_gained: i64,
}