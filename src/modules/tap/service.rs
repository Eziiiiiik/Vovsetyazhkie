// src/modules/tap/service.rs
use sqlx::PgPool;
use std::sync::Arc;
use super::models::*;
use super::repository::TapRepository;
use crate::modules::user::service::UserService;
use crate::modules::character::service::CharacterService; // <-- ДОБАВЛЕНО

#[derive(Clone)]
pub struct TapService {
    repository: Arc<TapRepository>,
    user_service: UserService,
    character_service: CharacterService, // <-- ДОБАВЛЕНО ПОЛЕ
}

impl TapService {
    pub fn new(
        pool: PgPool,
        user_service: UserService,
        character_service: CharacterService,
    ) -> Self {
        Self {
            repository: Arc::new(TapRepository::new(pool)),
            user_service,
            character_service,
        }
    }

    pub async fn process_taps(
        &self,
        telegram_id: i64,
        request: TapRequest,
    ) -> Result<TapResponse, TapError> {
        // 1. Валидация
        let valid_taps = self.validate_taps(&request)?;

        // 2. Получаем пользователя
        let tg_user = crate::modules::user::models::TelegramUser {
            id: telegram_id,
            username: None,
            first_name: None,
            last_name: None,
        };
        let user = self.user_service.get_or_create_user(&tg_user).await
            .map_err(|_| TapError::InvalidSession)?;

        // 3. Считаем энергию
        let energy_gained = valid_taps as i64 * user.energy_per_tap as i64;

        // 4. Обновляем баланс
        let updated_user = self.user_service.update_balance(user.id, 0, energy_gained).await
            .map_err(|_| TapError::InvalidSession)?;

        // 5. Добавляем XP через character_service (как в game модуле)
        let xp_gained = (valid_taps / 10) as i64;
        let level_up_result = if xp_gained > 0 {
            self.character_service.add_xp(user.id, xp_gained).await
                .map_err(|_| TapError::InvalidSession)?
        } else {
            None
        };

        // 6. Логируем
        let session_duration_ms = request.session_end - request.session_start;
        let taps_per_second = if session_duration_ms > 0 {
            (valid_taps as f64 / session_duration_ms as f64) * 1000.0
        } else {
            0.0
        };

        let _ = self.repository.log_taps(
            user.id,
            valid_taps,
            energy_gained,
            session_duration_ms,
            taps_per_second,
        ).await;

        // 7. Возвращаем ответ
        Ok(TapResponse {
            energy_gained,
            new_energy: updated_user.balance_energy,
            max_energy: updated_user.max_energy,
            xp_gained,
            level_up: level_up_result,
            valid_taps,
        })
    }

    fn validate_taps(&self, request: &TapRequest) -> Result<i32, TapError> {
        if request.taps_count > 100 {
            return Err(TapError::TooManyTaps);
        }

        let session_duration_ms = request.session_end - request.session_start;
        if session_duration_ms < 0 {
            return Err(TapError::InvalidSession);
        }

        let max_taps_allowed = (session_duration_ms as f64 / 100.0) as i32;

        if request.taps_count > max_taps_allowed {
            tracing::warn!(
                "User tried to tap {} times in {}ms (max allowed: {})",
                request.taps_count,
                session_duration_ms,
                max_taps_allowed
            );
            return Ok(max_taps_allowed.max(0));
        }

        Ok(request.taps_count)
    }
}