// src/modules/tap/service.rs
use sqlx::PgPool;
use std::sync::Arc;
use super::models::*;
use super::repository::TapRepository;
use crate::modules::user::service::UserService;

#[derive(Clone)]
pub struct TapService {
    repository: Arc<TapRepository>,
    user_service: UserService,
}

impl TapService {
    pub fn new(pool: PgPool, user_service: UserService) -> Self {
        Self {
            repository: Arc::new(TapRepository::new(pool)),
            user_service,
        }
    }

    /// 🎮 Обработать batch тапов
    pub async fn process_taps(
        &self,
        telegram_id: i64,
        request: TapRequest,
    ) -> Result<TapResponse, TapError> {
        // 1. Валидация запроса (защита от читеров)
        let valid_taps = self.validate_taps(&request)?;

        // 2. Получаем или создаем пользователя
        let tg_user = crate::modules::user::models::TelegramUser {
            id: telegram_id,
            username: None,
            first_name: None,
            last_name: None,
        };
        let user = self.user_service.get_or_create_user(&tg_user).await
            .map_err(|_| TapError::InvalidSession)?;

        // 3. Считаем, сколько энергии добавить
        let energy_gained = valid_taps as i64 * user.energy_per_tap as i64;

        // 4. Добавляем энергию (через user_service)
        let updated_user = self.user_service.update_balance(user.id, 0, energy_gained).await
            .map_err(|_| TapError::InvalidSession)?;

        // 5. Добавляем XP (1 XP за каждые 10 тапов)
        let xp_gained = (valid_taps / 10) as i64;
        let (_user, level_up_result) = if xp_gained > 0 {
            self.user_service.add_xp_and_check_level_up(user.id, xp_gained).await
                .map_err(|_| TapError::InvalidSession)?
        } else {
            (updated_user.clone(), None)
        };

        // 6. Логируем тапы (для аналитики)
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

        // 7. Возвращаем результат
        Ok(TapResponse {
            energy_gained,
            new_energy: updated_user.balance_energy,
            max_energy: updated_user.max_energy,
            xp_gained,
            level_up: level_up_result,
            valid_taps,
        })
    }

    /// 🛡️ ВАЛИДАЦИЯ ТАПОВ (защита от читеров)
    ///
    /// Правила:
    /// 1. Максимум 100 тапов за запрос
    /// 2. Максимум 10 тапов в секунду (физический лимит человека)
    /// 3. Минимальная длительность сессии: taps_count * 100мс
    fn validate_taps(&self, request: &TapRequest) -> Result<i32, TapError> {
        // Правило 1: Максимум 100 тапов за запрос
        if request.taps_count > 100 {
            return Err(TapError::TooManyTaps);
        }

        // Правило 2: Проверяем длительность сессии
        let session_duration_ms = request.session_end - request.session_start;

        if session_duration_ms < 0 {
            return Err(TapError::InvalidSession);
        }

        // Правило 3: Проверяем скорость тапов
        // Человек физически не может тапать быстрее 10 раз в секунду
        let max_taps_allowed = (session_duration_ms as f64 / 100.0) as i32; // 10 тапов/сек = 1 тап/100мс

        if request.taps_count > max_taps_allowed {
            // Читер пытается тапать слишком быстро
            // Возвращаем максимальное количество тапов, которое физически возможно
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