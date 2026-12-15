use std::env;

use config::{Config as ConfigBuilder, ConfigError, Environment};
use serde::Deserialize;

#[derive(Deserialize, Clone)]
#[allow(dead_code)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub rabbitmq_url: String,
    pub redis_url: Option<String>,
    pub log_level: String,
    pub max_rabbitmq_connection_retries: u32,
    pub jwt_secret: String,
    pub jwt_expiry_hours: i64,
    pub ip_hash_pepper: String,
    pub frontend_url: String,
    pub cors_allowed_origins: String,
    pub cors_max_age: u64,
    pub rabbitmq_publish_max_retries: u32,
    pub rabbitmq_publish_initial_retry_delay_ms: u64,
    pub rabbitmq_publish_max_retry_delay_ms: u64,
    pub circuit_breaker_failure_threshold: u32,
    pub circuit_breaker_cooldown_secs: u64,
    pub game_staleness_threshold_secs: u64,
    pub game_human_staleness_alert_secs: u64,
    pub game_human_staleness_kick_secs: u64,
    pub db_pool_max_connections: u32,
    pub db_pool_min_connections: u32,
    pub db_pool_connect_timeout_secs: u64,
    pub db_pool_acquire_timeout_secs: u64,
    pub db_pool_idle_timeout_secs: u64,
    pub db_pool_max_lifetime_secs: u64,
    pub db_pool_metrics_interval_secs: u64,
    pub process_metrics_interval_secs: u64,
    pub benchmark_mode: bool,
    pub enable_api_docs: bool,
    pub benchmark_bot_delay_ms: u64,
    pub benchmark_skip_credit_check: bool,
    pub freeze_duration_secs: u64,
    pub default_credit: i32,
    pub unfreeze_credit_no_payment: i32,
    pub unfreeze_credit_with_payment: i32,
    pub paypal_client_id: String,
    pub paypal_client_secret: String,
    pub paypal_mode: String,
    pub paypal_unfreeze_amount_eur: String,
    pub paypal_topup_amount_eur: String,
    pub paypal_sandbox_url: String,
    pub paypal_live_url: String,
    pub payment_provider: String,
    pub stripe_secret_key: String,
    pub stripe_publishable_key: String,
    pub stripe_webhook_secret: String,
    pub stripe_connect_client_id: String,
    pub stripe_connect_account_country: String,
    pub stripe_topup_bundles_eur_cents: String,
    pub stripe_unfreeze_amount_eur: String,
    pub stripe_version: String,
    pub topup_credit_amount: i32,
    pub topup_credits_per_eur: i32,
    pub topup_monthly_limit_eur_cents: i32,
    pub benchmark_api_token: String,
    pub rate_limit_default_max_requests: u64,
    pub rate_limit_default_window_seconds: u64,
    pub rate_limit_contact_max_requests: u64,
    pub rate_limit_contact_window_seconds: u64,
    pub rate_limit_register_max_requests: u64,
    pub rate_limit_register_window_seconds: u64,
    pub rate_limit_login_max_requests: u64,
    pub rate_limit_login_window_seconds: u64,
    pub rate_limit_forgot_password_max_requests: u64,
    pub rate_limit_forgot_password_window_seconds: u64,
    pub rate_limit_reset_password_max_requests: u64,
    pub rate_limit_reset_password_window_seconds: u64,
    pub room_max_players: i32,
    pub run_staleness_timeout_secs: u64,
    pub redis_publish_max_retries: u32,
    pub redis_publish_retry_base_delay_ms: u64,
    pub redis_publish_retry_max_delay_ms: u64,
    pub redis_event_buffer_max_size: usize,
    pub redis_event_buffer_flush_interval_secs: u64,
    pub redis_pool_size: usize,
    pub ws_heartbeat_interval_secs: u64,
    pub ws_heartbeat_timeout_secs: u64,
    pub ws_spectator_resync_interval_secs: u64,
    pub ws_shard_count: usize,
    pub bot_chain_max_retries: u32,
    pub bot_chain_retry_base_delay_ms: u64,
    pub scheduler_task_max_restarts: u32,
    pub run_completion_max_retries: u32,
    pub redis_subscriber_retry_max_delay_secs: u64,
    pub cashout_enabled: bool,
    pub cashout_credits_per_eur: i32,
    pub cashout_min_credits: i32,
    pub cashout_max_eur_cents: i32,
    pub cashout_admin_email: String,
    pub cashout_auto_reject_after_secs: u64,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("database_url", &self.database_url)
            .field("rabbitmq_url", &self.rabbitmq_url)
            .field("redis_url", &self.redis_url)
            .field("log_level", &self.log_level)
            .field(
                "max_rabbitmq_connection_retries",
                &self.max_rabbitmq_connection_retries,
            )
            .field("jwt_secret", &"***")
            .field("jwt_expiry_hours", &self.jwt_expiry_hours)
            .field("ip_hash_pepper", &"***")
            .field("frontend_url", &self.frontend_url)
            .field("cors_allowed_origins", &self.cors_allowed_origins)
            .field("cors_max_age", &self.cors_max_age)
            .field(
                "rabbitmq_publish_max_retries",
                &self.rabbitmq_publish_max_retries,
            )
            .field(
                "rabbitmq_publish_initial_retry_delay_ms",
                &self.rabbitmq_publish_initial_retry_delay_ms,
            )
            .field(
                "rabbitmq_publish_max_retry_delay_ms",
                &self.rabbitmq_publish_max_retry_delay_ms,
            )
            .field(
                "circuit_breaker_failure_threshold",
                &self.circuit_breaker_failure_threshold,
            )
            .field(
                "circuit_breaker_cooldown_secs",
                &self.circuit_breaker_cooldown_secs,
            )
            .field(
                "game_staleness_threshold_secs",
                &self.game_staleness_threshold_secs,
            )
            .field(
                "game_human_staleness_alert_secs",
                &self.game_human_staleness_alert_secs,
            )
            .field(
                "game_human_staleness_kick_secs",
                &self.game_human_staleness_kick_secs,
            )
            .field("db_pool_max_connections", &self.db_pool_max_connections)
            .field("db_pool_min_connections", &self.db_pool_min_connections)
            .field(
                "db_pool_connect_timeout_secs",
                &self.db_pool_connect_timeout_secs,
            )
            .field(
                "db_pool_acquire_timeout_secs",
                &self.db_pool_acquire_timeout_secs,
            )
            .field("db_pool_idle_timeout_secs", &self.db_pool_idle_timeout_secs)
            .field("db_pool_max_lifetime_secs", &self.db_pool_max_lifetime_secs)
            .field(
                "db_pool_metrics_interval_secs",
                &self.db_pool_metrics_interval_secs,
            )
            .field(
                "process_metrics_interval_secs",
                &self.process_metrics_interval_secs,
            )
            .field("benchmark_mode", &self.benchmark_mode)
            .field("benchmark_bot_delay_ms", &self.benchmark_bot_delay_ms)
            .field(
                "benchmark_skip_credit_check",
                &self.benchmark_skip_credit_check,
            )
            .field("freeze_duration_secs", &self.freeze_duration_secs)
            .field("default_credit", &self.default_credit)
            .field(
                "unfreeze_credit_no_payment",
                &self.unfreeze_credit_no_payment,
            )
            .field(
                "unfreeze_credit_with_payment",
                &self.unfreeze_credit_with_payment,
            )
            .field("paypal_client_id", &"***")
            .field("paypal_client_secret", &"***")
            .field("paypal_mode", &self.paypal_mode)
            .field(
                "paypal_unfreeze_amount_eur",
                &self.paypal_unfreeze_amount_eur,
            )
            .field("paypal_topup_amount_eur", &self.paypal_topup_amount_eur)
            .field("paypal_sandbox_url", &self.paypal_sandbox_url)
            .field("paypal_live_url", &self.paypal_live_url)
            .field("payment_provider", &self.payment_provider)
            .field("stripe_secret_key", &"***")
            .field("stripe_publishable_key", &self.stripe_publishable_key)
            .field("stripe_webhook_secret", &"***")
            .field("stripe_connect_client_id", &self.stripe_connect_client_id)
            .field(
                "stripe_connect_account_country",
                &self.stripe_connect_account_country,
            )
            .field(
                "stripe_topup_bundles_eur_cents",
                &self.stripe_topup_bundles_eur_cents,
            )
            .field(
                "stripe_unfreeze_amount_eur",
                &self.stripe_unfreeze_amount_eur,
            )
            .field("stripe_version", &self.stripe_version)
            .field("topup_credit_amount", &self.topup_credit_amount)
            .field("topup_credits_per_eur", &self.topup_credits_per_eur)
            .field(
                "topup_monthly_limit_eur_cents",
                &self.topup_monthly_limit_eur_cents,
            )
            .field("benchmark_api_token", &"***")
            .field(
                "rate_limit_default_max_requests",
                &self.rate_limit_default_max_requests,
            )
            .field(
                "rate_limit_default_window_seconds",
                &self.rate_limit_default_window_seconds,
            )
            .field(
                "rate_limit_contact_max_requests",
                &self.rate_limit_contact_max_requests,
            )
            .field(
                "rate_limit_contact_window_seconds",
                &self.rate_limit_contact_window_seconds,
            )
            .field(
                "rate_limit_register_max_requests",
                &self.rate_limit_register_max_requests,
            )
            .field(
                "rate_limit_register_window_seconds",
                &self.rate_limit_register_window_seconds,
            )
            .field(
                "rate_limit_login_max_requests",
                &self.rate_limit_login_max_requests,
            )
            .field(
                "rate_limit_login_window_seconds",
                &self.rate_limit_login_window_seconds,
            )
            .field(
                "rate_limit_forgot_password_max_requests",
                &self.rate_limit_forgot_password_max_requests,
            )
            .field(
                "rate_limit_forgot_password_window_seconds",
                &self.rate_limit_forgot_password_window_seconds,
            )
            .field(
                "rate_limit_reset_password_max_requests",
                &self.rate_limit_reset_password_max_requests,
            )
            .field(
                "rate_limit_reset_password_window_seconds",
                &self.rate_limit_reset_password_window_seconds,
            )
            .field("room_max_players", &self.room_max_players)
            .field(
                "run_staleness_timeout_secs",
                &self.run_staleness_timeout_secs,
            )
            .field("redis_publish_max_retries", &self.redis_publish_max_retries)
            .field(
                "redis_publish_retry_base_delay_ms",
                &self.redis_publish_retry_base_delay_ms,
            )
            .field(
                "redis_publish_retry_max_delay_ms",
                &self.redis_publish_retry_max_delay_ms,
            )
            .field(
                "redis_event_buffer_max_size",
                &self.redis_event_buffer_max_size,
            )
            .field(
                "redis_event_buffer_flush_interval_secs",
                &self.redis_event_buffer_flush_interval_secs,
            )
            .field("redis_pool_size", &self.redis_pool_size)
            .field(
                "ws_heartbeat_interval_secs",
                &self.ws_heartbeat_interval_secs,
            )
            .field("ws_heartbeat_timeout_secs", &self.ws_heartbeat_timeout_secs)
            .field(
                "ws_spectator_resync_interval_secs",
                &self.ws_spectator_resync_interval_secs,
            )
            .field("ws_shard_count", &self.ws_shard_count)
            .field("bot_chain_max_retries", &self.bot_chain_max_retries)
            .field(
                "bot_chain_retry_base_delay_ms",
                &self.bot_chain_retry_base_delay_ms,
            )
            .field(
                "scheduler_task_max_restarts",
                &self.scheduler_task_max_restarts,
            )
            .field(
                "run_completion_max_retries",
                &self.run_completion_max_retries,
            )
            .field(
                "redis_subscriber_retry_max_delay_secs",
                &self.redis_subscriber_retry_max_delay_secs,
            )
            .field("cashout_enabled", &self.cashout_enabled)
            .field("cashout_credits_per_eur", &self.cashout_credits_per_eur)
            .field("cashout_min_credits", &self.cashout_min_credits)
            .field("cashout_max_eur_cents", &self.cashout_max_eur_cents)
            .field("cashout_admin_email", &self.cashout_admin_email)
            .field(
                "cashout_auto_reject_after_secs",
                &self.cashout_auto_reject_after_secs,
            )
            .finish()
    }
}

/// Resolve the admin mailbox that receives cashout notifications.
///
/// Prefers the dedicated `CASHOUT_ADMIN_EMAIL`, then falls back to the contact
/// address and finally the SMTP sender so an operator always receives the alert
/// even when the dedicated variable is unset or left empty.
fn cashout_admin_email_from_env() -> String {
    resolve_cashout_admin_email(|key| env::var(key).ok())
}

/// Pure core of [`cashout_admin_email_from_env`] so the fallback chain can be
/// unit-tested without mutating process-wide environment variables.
fn resolve_cashout_admin_email(lookup: impl Fn(&str) -> Option<String>) -> String {
    for key in ["CASHOUT_ADMIN_EMAIL", "CONTACT_TO_EMAIL", "SMTP_FROM_EMAIL"] {
        if let Some(value) = lookup(key) {
            let value = value.trim().to_string();
            if !value.is_empty() {
                return value;
            }
        }
    }
    "noreply@example.com".to_string()
}

/// Validate credit-rate configuration invariants so a misconfigured
/// environment fails fast at startup instead of silently producing wrong
/// topup/cashout conversions.
///
/// Pure so it can be unit-tested without mutating process-wide environment
/// variables.
fn validate_credit_rates(
    topup_credits_per_eur: i32,
    cashout_credits_per_eur: i32,
    cashout_min_credits: i32,
) -> Result<(), ConfigError> {
    if topup_credits_per_eur <= 0 {
        return Err(ConfigError::Message(
            "TOPUP_CREDITS_PER_EUR must be positive".into(),
        ));
    }
    if cashout_credits_per_eur <= 0 {
        return Err(ConfigError::Message(
            "CASHOUT_CREDITS_PER_EUR must be positive".into(),
        ));
    }
    if cashout_min_credits <= 0 {
        return Err(ConfigError::Message(
            "CASHOUT_MIN_CREDITS must be positive".into(),
        ));
    }
    if cashout_min_credits % cashout_credits_per_eur != 0 {
        return Err(ConfigError::Message(
            "CASHOUT_MIN_CREDITS must be a multiple of CASHOUT_CREDITS_PER_EUR".into(),
        ));
    }
    Ok(())
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        dotenv::dotenv().ok();

        let cfg = ConfigBuilder::builder()
            .set_default("host", "127.0.0.1")?
            .set_default("port", "5000")?
            .set_default(
                "database_url",
                "postgres://postgres:postgres@localhost:5432/jambo",
            )?
            .set_default("rabbitmq_url", "amqp://guest:guest@localhost:5672/%2f")?
            .set_default("log_level", "info")?
            .set_default("max_rabbitmq_connection_retries", "10")?
            .set_default(
                "jwt_secret",
                "super-secret-key-change-me-in-production-please-do-it-now",
            )?
            .set_default("jwt_expiry_hours", "24")?
            .set_default("ip_hash_pepper", "ip-pepper-change-me-1234567890abcdef")?
            .set_default("frontend_url", "http://localhost:5173")?
            .set_default("rabbitmq_publish_max_retries", "3")?
            .set_default("rabbitmq_publish_initial_retry_delay_ms", "100")?
            .set_default("rabbitmq_publish_max_retry_delay_ms", "5000")?
            .set_default("circuit_breaker_failure_threshold", "5")?
            .set_default("circuit_breaker_cooldown_secs", "30")?
            .set_default("game_staleness_threshold_secs", "60")?
            .set_default("db_pool_max_connections", "100")?
            .set_default("db_pool_min_connections", "5")?
            .set_default("db_pool_connect_timeout_secs", "8")?
            .set_default("db_pool_acquire_timeout_secs", "8")?
            .set_default("db_pool_idle_timeout_secs", "300")?
            .set_default("db_pool_max_lifetime_secs", "1800")?
            .set_default("db_pool_metrics_interval_secs", "30")?
            .set_default("process_metrics_interval_secs", "15")?
            .set_default("benchmark_mode", "false")?
            .set_default("enable_api_docs", "false")?
            .set_default("benchmark_bot_delay_ms", "100")?
            .set_default("benchmark_skip_credit_check", "true")?
            .set_default("freeze_duration_secs", "86400")?
            .set_default("default_credit", "100")?
            .set_default("unfreeze_credit_no_payment", "50")?
            .set_default("unfreeze_credit_with_payment", "312")?
            .set_default("paypal_client_id", "")?
            .set_default("paypal_client_secret", "")?
            .set_default("paypal_mode", "sandbox")?
            .set_default("paypal_unfreeze_amount_eur", "1.25")?
            .set_default("paypal_topup_amount_eur", "1.00")?
            .set_default("paypal_sandbox_url", "https://api-m.sandbox.paypal.com")?
            .set_default("paypal_live_url", "https://api-m.paypal.com")?
            .set_default("payment_provider", "paypal")?
            .set_default("stripe_secret_key", "")?
            .set_default("stripe_publishable_key", "")?
            .set_default("stripe_webhook_secret", "")?
            .set_default("stripe_connect_client_id", "")?
            .set_default("stripe_connect_account_country", "FR")?
            .set_default("stripe_topup_bundles_eur_cents", "500,1000")?
            .set_default("stripe_unfreeze_amount_eur", "1.25")?
            .set_default("stripe_version", "2026-11-18.endive")?
            .set_default("topup_credit_amount", "250")?
            .set_default("topup_credits_per_eur", "250")?
            .set_default("topup_monthly_limit_eur_cents", "10000")?
            .set_default("benchmark_api_token", "")?
            .set_default("cors_allowed_origins", "http://localhost:5173")?
            .set_default("cors_max_age", "3600")?
            .set_default("rate_limit_default_max_requests", "120")?
            .set_default("rate_limit_default_window_seconds", "3600")?
            .set_default("rate_limit_contact_max_requests", "5")?
            .set_default("rate_limit_contact_window_seconds", "60")?
            .set_default("rate_limit_register_max_requests", "3")?
            .set_default("rate_limit_register_window_seconds", "3600")?
            .set_default("rate_limit_login_max_requests", "10")?
            .set_default("rate_limit_login_window_seconds", "60")?
            .set_default("game_human_staleness_alert_secs", "900")?
            .set_default("game_human_staleness_kick_secs", "1800")?
            .set_default("rate_limit_forgot_password_max_requests", "3")?
            .set_default("rate_limit_forgot_password_window_seconds", "3600")?
            .set_default("rate_limit_reset_password_max_requests", "10")?
            .set_default("rate_limit_reset_password_window_seconds", "60")?
            .set_default("room_max_players", "4")?
            .set_default("run_staleness_timeout_secs", "1800")?
            .set_default("redis_publish_max_retries", "3")?
            .set_default("redis_publish_retry_base_delay_ms", "100")?
            .set_default("redis_publish_retry_max_delay_ms", "1000")?
            .set_default("redis_event_buffer_max_size", "1000")?
            .set_default("redis_event_buffer_flush_interval_secs", "5")?
            .set_default("redis_pool_size", "16")?
            .set_default("ws_heartbeat_interval_secs", "30")?
            .set_default("ws_heartbeat_timeout_secs", "90")?
            .set_default("ws_spectator_resync_interval_secs", "10")?
            .set_default("ws_shard_count", "0")?
            .set_default("bot_chain_max_retries", "3")?
            .set_default("bot_chain_retry_base_delay_ms", "500")?
            .set_default("scheduler_task_max_restarts", "3")?
            .set_default("run_completion_max_retries", "3")?
            .set_default("redis_subscriber_retry_max_delay_secs", "30")?
            .set_default("cashout_enabled", "false")?
            .set_default("cashout_credits_per_eur", "300")?
            .set_default("cashout_min_credits", "300")?
            .set_default("cashout_max_eur_cents", "2000")?
            .set_default("cashout_admin_email", "")?
            .set_default("cashout_auto_reject_after_secs", "86400")?
            .add_source(Environment::default())
            .build()?;

        let mut settings: Self = cfg.try_deserialize()?;
        if settings.cashout_admin_email.trim().is_empty() {
            settings.cashout_admin_email = cashout_admin_email_from_env();
        }

        validate_credit_rates(
            settings.topup_credits_per_eur,
            settings.cashout_credits_per_eur,
            settings.cashout_min_credits,
        )?;

        Ok(settings)
    }

    pub fn cors_middleware(&self) -> actix_cors::Cors {
        use actix_cors::Cors;

        let mut cors = Cors::default()
            .allow_any_method()
            .allow_any_header()
            .supports_credentials()
            .max_age(self.cors_max_age as usize);

        let origins: Vec<&str> = self
            .cors_allowed_origins
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

        if origins.contains(&"*") {
            cors = cors.allow_any_origin();
        } else {
            for origin in origins {
                cors = cors.allowed_origin(origin);
            }
        }

        cors
    }

    #[allow(clippy::should_implement_trait)]
    #[allow(dead_code)]
    pub fn default() -> Self {
        Self {
            host: env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "5000".to_string())
                .parse()
                .unwrap_or(5000),
            database_url: env::var("DATABASE_URL").unwrap_or_else(|_| {
                "postgres://postgres:postgres@localhost:5432/jambo".to_string()
            }),
            rabbitmq_url: env::var("RABBITMQ_URL")
                .unwrap_or_else(|_| "amqp://guest:guest@localhost:5672/%2f".to_string()),
            redis_url: env::var("REDIS_URL").ok(),
            log_level: env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
            max_rabbitmq_connection_retries: env::var("MAX_RABBITMQ_CONNECTION_RETRIES")
                .unwrap_or_else(|_| "10".to_string())
                .parse()
                .unwrap_or(10),
            jwt_secret: env::var("JWT_SECRET").unwrap_or_else(|_| {
                "super-secret-key-change-me-in-production-please-do-it-now".to_string()
            }),
            jwt_expiry_hours: env::var("JWT_EXPIRY_HOURS")
                .unwrap_or_else(|_| "24".to_string())
                .parse()
                .unwrap_or(24),
            ip_hash_pepper: env::var("IP_HASH_PEPPER")
                .unwrap_or_else(|_| "ip-pepper-change-me-1234567890abcdef".to_string()),
            frontend_url: env::var("FRONTEND_URL")
                .unwrap_or_else(|_| "http://localhost:5173".to_string()),
            rabbitmq_publish_max_retries: env::var("RABBITMQ_PUBLISH_MAX_RETRIES")
                .unwrap_or_else(|_| "3".to_string())
                .parse()
                .unwrap_or(3),
            rabbitmq_publish_initial_retry_delay_ms: env::var(
                "RABBITMQ_PUBLISH_INITIAL_RETRY_DELAY_MS",
            )
            .unwrap_or_else(|_| "100".to_string())
            .parse()
            .unwrap_or(100),
            rabbitmq_publish_max_retry_delay_ms: env::var("RABBITMQ_PUBLISH_MAX_RETRY_DELAY_MS")
                .unwrap_or_else(|_| "5000".to_string())
                .parse()
                .unwrap_or(5000),
            circuit_breaker_failure_threshold: env::var("CIRCUIT_BREAKER_FAILURE_THRESHOLD")
                .unwrap_or_else(|_| "5".to_string())
                .parse()
                .unwrap_or(5),
            circuit_breaker_cooldown_secs: env::var("CIRCUIT_BREAKER_COOLDOWN_SECS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .unwrap_or(30),
            game_staleness_threshold_secs: env::var("GAME_STALENESS_THRESHOLD_SECS")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .unwrap_or(60),
            game_human_staleness_alert_secs: env::var("GAME_HUMAN_STALENESS_ALERT_SECS")
                .unwrap_or_else(|_| "900".to_string())
                .parse()
                .unwrap_or(900),
            game_human_staleness_kick_secs: env::var("GAME_HUMAN_STALENESS_KICK_SECS")
                .unwrap_or_else(|_| "1800".to_string())
                .parse()
                .unwrap_or(1800),
            db_pool_max_connections: env::var("DB_POOL_MAX_CONNECTIONS")
                .unwrap_or_else(|_| "100".to_string())
                .parse()
                .unwrap_or(100),
            db_pool_min_connections: env::var("DB_POOL_MIN_CONNECTIONS")
                .unwrap_or_else(|_| "5".to_string())
                .parse()
                .unwrap_or(5),
            db_pool_connect_timeout_secs: env::var("DB_POOL_CONNECT_TIMEOUT_SECS")
                .unwrap_or_else(|_| "8".to_string())
                .parse()
                .unwrap_or(8),
            db_pool_acquire_timeout_secs: env::var("DB_POOL_ACQUIRE_TIMEOUT_SECS")
                .unwrap_or_else(|_| "8".to_string())
                .parse()
                .unwrap_or(8),
            db_pool_idle_timeout_secs: env::var("DB_POOL_IDLE_TIMEOUT_SECS")
                .unwrap_or_else(|_| "300".to_string())
                .parse()
                .unwrap_or(300),
            db_pool_max_lifetime_secs: env::var("DB_POOL_MAX_LIFETIME_SECS")
                .unwrap_or_else(|_| "1800".to_string())
                .parse()
                .unwrap_or(1800),
            db_pool_metrics_interval_secs: env::var("DB_POOL_METRICS_INTERVAL_SECS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .unwrap_or(30),
            process_metrics_interval_secs: env::var("PROCESS_METRICS_INTERVAL_SECS")
                .unwrap_or_else(|_| "15".to_string())
                .parse()
                .unwrap_or(15),
            benchmark_mode: env::var("BENCHMARK_MODE")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
            enable_api_docs: env::var("ENABLE_API_DOCS")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
            benchmark_bot_delay_ms: env::var("BENCHMARK_BOT_DELAY_MS")
                .unwrap_or_else(|_| "100".to_string())
                .parse()
                .unwrap_or(100),
            benchmark_skip_credit_check: env::var("BENCHMARK_SKIP_CREDIT_CHECK")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            freeze_duration_secs: env::var("FREEZE_DURATION_SECS")
                .unwrap_or_else(|_| "86400".to_string())
                .parse()
                .unwrap_or(86400),
            default_credit: env::var("DEFAULT_CREDIT")
                .unwrap_or_else(|_| "100".to_string())
                .parse()
                .unwrap_or(100),
            unfreeze_credit_no_payment: env::var("UNFREEZE_CREDIT_NO_PAYMENT")
                .unwrap_or_else(|_| "50".to_string())
                .parse()
                .unwrap_or(50),
            unfreeze_credit_with_payment: env::var("UNFREEZE_CREDIT_WITH_PAYMENT")
                .unwrap_or_else(|_| "312".to_string())
                .parse()
                .unwrap_or(312),
            paypal_client_id: env::var("PAYPAL_CLIENT_ID").unwrap_or_default(),
            paypal_client_secret: env::var("PAYPAL_CLIENT_SECRET").unwrap_or_default(),
            paypal_mode: env::var("PAYPAL_MODE").unwrap_or_else(|_| "sandbox".to_string()),
            paypal_unfreeze_amount_eur: env::var("PAYPAL_UNFREEZE_AMOUNT_EUR")
                .unwrap_or_else(|_| "1.25".to_string()),
            paypal_topup_amount_eur: env::var("PAYPAL_TOPUP_AMOUNT_EUR")
                .unwrap_or_else(|_| "1.00".to_string()),
            paypal_sandbox_url: env::var("PAYPAL_SANDBOX_URL")
                .unwrap_or_else(|_| "https://api-m.sandbox.paypal.com".to_string()),
            paypal_live_url: env::var("PAYPAL_LIVE_URL")
                .unwrap_or_else(|_| "https://api-m.paypal.com".to_string()),
            payment_provider: env::var("PAYMENT_PROVIDER").unwrap_or_else(|_| "paypal".to_string()),
            stripe_secret_key: env::var("STRIPE_SECRET_KEY").unwrap_or_default(),
            stripe_publishable_key: env::var("STRIPE_PUBLISHABLE_KEY").unwrap_or_default(),
            stripe_webhook_secret: env::var("STRIPE_WEBHOOK_SECRET").unwrap_or_default(),
            stripe_connect_client_id: env::var("STRIPE_CONNECT_CLIENT_ID").unwrap_or_default(),
            stripe_connect_account_country: env::var("STRIPE_CONNECT_ACCOUNT_COUNTRY")
                .unwrap_or_else(|_| "FR".to_string()),
            stripe_topup_bundles_eur_cents: env::var("STRIPE_TOPUP_BUNDLES_EUR_CENTS")
                .unwrap_or_else(|_| "500,1000".to_string()),
            stripe_unfreeze_amount_eur: env::var("STRIPE_UNFREEZE_AMOUNT_EUR")
                .unwrap_or_else(|_| "1.25".to_string()),
            stripe_version: env::var("STRIPE_VERSION")
                .unwrap_or_else(|_| "2026-11-18.endive".to_string()),
            topup_credit_amount: env::var("TOPUP_CREDIT_AMOUNT")
                .unwrap_or_else(|_| "250".to_string())
                .parse()
                .unwrap_or(250),
            topup_credits_per_eur: env::var("TOPUP_CREDITS_PER_EUR")
                .unwrap_or_else(|_| "250".to_string())
                .parse()
                .unwrap_or(250),
            topup_monthly_limit_eur_cents: env::var("TOPUP_MONTHLY_LIMIT_EUR_CENTS")
                .unwrap_or_else(|_| "10000".to_string())
                .parse()
                .unwrap_or(10000),
            benchmark_api_token: env::var("BENCHMARK_API_TOKEN").unwrap_or_default(),
            cors_allowed_origins: env::var("CORS_ALLOWED_ORIGINS")
                .unwrap_or_else(|_| "http://localhost:5173".to_string()),
            cors_max_age: env::var("CORS_MAX_AGE")
                .unwrap_or_else(|_| "3600".to_string())
                .parse()
                .unwrap_or(3600),
            rate_limit_default_max_requests: env::var("RATE_LIMIT_DEFAULT_MAX_REQUESTS")
                .unwrap_or_else(|_| "120".to_string())
                .parse()
                .unwrap_or(120),
            rate_limit_default_window_seconds: env::var("RATE_LIMIT_DEFAULT_WINDOW_SECONDS")
                .unwrap_or_else(|_| "3600".to_string())
                .parse()
                .unwrap_or(3600),
            rate_limit_contact_max_requests: env::var("RATE_LIMIT_CONTACT_MAX_REQUESTS")
                .unwrap_or_else(|_| "5".to_string())
                .parse()
                .unwrap_or(5),
            rate_limit_contact_window_seconds: env::var("RATE_LIMIT_CONTACT_WINDOW_SECONDS")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .unwrap_or(60),
            rate_limit_register_max_requests: env::var("RATE_LIMIT_REGISTER_MAX_REQUESTS")
                .unwrap_or_else(|_| "3".to_string())
                .parse()
                .unwrap_or(3),
            rate_limit_register_window_seconds: env::var("RATE_LIMIT_REGISTER_WINDOW_SECONDS")
                .unwrap_or_else(|_| "3600".to_string())
                .parse()
                .unwrap_or(3600),
            rate_limit_login_max_requests: env::var("RATE_LIMIT_LOGIN_MAX_REQUESTS")
                .unwrap_or_else(|_| "10".to_string())
                .parse()
                .unwrap_or(10),
            rate_limit_login_window_seconds: env::var("RATE_LIMIT_LOGIN_WINDOW_SECONDS")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .unwrap_or(60),
            rate_limit_forgot_password_max_requests: env::var(
                "RATE_LIMIT_FORGOT_PASSWORD_MAX_REQUESTS",
            )
            .unwrap_or_else(|_| "3".to_string())
            .parse()
            .unwrap_or(3),
            rate_limit_forgot_password_window_seconds: env::var(
                "RATE_LIMIT_FORGOT_PASSWORD_WINDOW_SECONDS",
            )
            .unwrap_or_else(|_| "3600".to_string())
            .parse()
            .unwrap_or(3600),
            rate_limit_reset_password_max_requests: env::var(
                "RATE_LIMIT_RESET_PASSWORD_MAX_REQUESTS",
            )
            .unwrap_or_else(|_| "10".to_string())
            .parse()
            .unwrap_or(10),
            rate_limit_reset_password_window_seconds: env::var(
                "RATE_LIMIT_RESET_PASSWORD_WINDOW_SECONDS",
            )
            .unwrap_or_else(|_| "60".to_string())
            .parse()
            .unwrap_or(60),
            room_max_players: env::var("ROOM_MAX_PLAYERS")
                .unwrap_or_else(|_| "4".to_string())
                .parse()
                .unwrap_or(4),
            run_staleness_timeout_secs: env::var("RUN_STALENESS_TIMEOUT_SECS")
                .unwrap_or_else(|_| "1800".to_string())
                .parse()
                .unwrap_or(1800),
            redis_publish_max_retries: env::var("REDIS_PUBLISH_MAX_RETRIES")
                .unwrap_or_else(|_| "3".to_string())
                .parse()
                .unwrap_or(3),
            redis_publish_retry_base_delay_ms: env::var("REDIS_PUBLISH_RETRY_BASE_DELAY_MS")
                .unwrap_or_else(|_| "100".to_string())
                .parse()
                .unwrap_or(100),
            redis_publish_retry_max_delay_ms: env::var("REDIS_PUBLISH_RETRY_MAX_DELAY_MS")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()
                .unwrap_or(1000),
            redis_event_buffer_max_size: env::var("REDIS_EVENT_BUFFER_MAX_SIZE")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()
                .unwrap_or(1000),
            redis_event_buffer_flush_interval_secs: env::var(
                "REDIS_EVENT_BUFFER_FLUSH_INTERVAL_SECS",
            )
            .unwrap_or_else(|_| "5".to_string())
            .parse()
            .unwrap_or(5),
            redis_pool_size: env::var("REDIS_POOL_SIZE")
                .unwrap_or_else(|_| "16".to_string())
                .parse()
                .unwrap_or(16),
            ws_heartbeat_interval_secs: env::var("WS_HEARTBEAT_INTERVAL_SECS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .unwrap_or(30),
            ws_heartbeat_timeout_secs: env::var("WS_HEARTBEAT_TIMEOUT_SECS")
                .unwrap_or_else(|_| "90".to_string())
                .parse()
                .unwrap_or(90),
            ws_spectator_resync_interval_secs: env::var("WS_SPECTATOR_RESYNC_INTERVAL_SECS")
                .unwrap_or_else(|_| "10".to_string())
                .parse()
                .unwrap_or(10),
            ws_shard_count: env::var("WS_SHARD_COUNT")
                .unwrap_or_else(|_| "0".to_string())
                .parse()
                .unwrap_or(0),
            bot_chain_max_retries: env::var("BOT_CHAIN_MAX_RETRIES")
                .unwrap_or_else(|_| "3".to_string())
                .parse()
                .unwrap_or(3),
            bot_chain_retry_base_delay_ms: env::var("BOT_CHAIN_RETRY_BASE_DELAY_MS")
                .unwrap_or_else(|_| "500".to_string())
                .parse()
                .unwrap_or(500),
            scheduler_task_max_restarts: env::var("SCHEDULER_TASK_MAX_RESTARTS")
                .unwrap_or_else(|_| "3".to_string())
                .parse()
                .unwrap_or(3),
            run_completion_max_retries: env::var("RUN_COMPLETION_MAX_RETRIES")
                .unwrap_or_else(|_| "3".to_string())
                .parse()
                .unwrap_or(3),
            redis_subscriber_retry_max_delay_secs: env::var(
                "REDIS_SUBSCRIBER_RETRY_MAX_DELAY_SECS",
            )
            .unwrap_or_else(|_| "30".to_string())
            .parse()
            .unwrap_or(30),
            cashout_enabled: env::var("CASHOUT_ENABLED")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
            cashout_credits_per_eur: env::var("CASHOUT_CREDITS_PER_EUR")
                .unwrap_or_else(|_| "300".to_string())
                .parse()
                .unwrap_or(300),
            cashout_min_credits: env::var("CASHOUT_MIN_CREDITS")
                .unwrap_or_else(|_| "300".to_string())
                .parse()
                .unwrap_or(300),
            cashout_max_eur_cents: env::var("CASHOUT_MAX_EUR_CENTS")
                .unwrap_or_else(|_| "2000".to_string())
                .parse()
                .unwrap_or(2000),
            cashout_admin_email: cashout_admin_email_from_env(),
            cashout_auto_reject_after_secs: env::var("CASHOUT_AUTO_REJECT_AFTER_SECS")
                .unwrap_or_else(|_| "86400".to_string())
                .parse()
                .unwrap_or(86400),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup_from(values: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = values
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |key| map.get(key).cloned()
    }

    #[test]
    fn prefers_cashout_admin_email() {
        let resolve = resolve_cashout_admin_email(lookup_from(&[
            ("CASHOUT_ADMIN_EMAIL", "admin@example.com"),
            ("CONTACT_TO_EMAIL", "contact@example.com"),
        ]));
        assert_eq!(resolve, "admin@example.com");
    }

    #[test]
    fn falls_back_to_contact_email() {
        let resolve = resolve_cashout_admin_email(lookup_from(&[(
            "CONTACT_TO_EMAIL",
            "contact@example.com",
        )]));
        assert_eq!(resolve, "contact@example.com");
    }

    #[test]
    fn falls_back_to_smtp_from_email() {
        let resolve =
            resolve_cashout_admin_email(lookup_from(&[("SMTP_FROM_EMAIL", "noreply@example.com")]));
        assert_eq!(resolve, "noreply@example.com");
    }

    #[test]
    fn ignores_empty_values() {
        let resolve = resolve_cashout_admin_email(lookup_from(&[
            ("CASHOUT_ADMIN_EMAIL", ""),
            ("CONTACT_TO_EMAIL", "   "),
            ("SMTP_FROM_EMAIL", "noreply@example.com"),
        ]));
        assert_eq!(resolve, "noreply@example.com");
    }

    #[test]
    fn falls_back_to_default_when_nothing_set() {
        let resolve = resolve_cashout_admin_email(lookup_from(&[]));
        assert_eq!(resolve, "noreply@example.com");
    }

    #[test]
    fn accepts_valid_credit_rates() {
        assert!(validate_credit_rates(250, 300, 300).is_ok());
        assert!(validate_credit_rates(260, 292, 292).is_ok());
    }

    #[test]
    fn rejects_non_positive_topup_credits_per_eur() {
        assert!(validate_credit_rates(0, 300, 300).is_err());
        assert!(validate_credit_rates(-250, 300, 300).is_err());
    }

    #[test]
    fn rejects_non_positive_cashout_credits_per_eur() {
        assert!(validate_credit_rates(250, 0, 300).is_err());
        assert!(validate_credit_rates(250, -300, 300).is_err());
    }

    #[test]
    fn rejects_non_positive_cashout_min_credits() {
        assert!(validate_credit_rates(250, 300, 0).is_err());
        assert!(validate_credit_rates(250, 300, -300).is_err());
    }

    #[test]
    fn rejects_cashout_min_credits_not_multiple_of_rate() {
        assert!(validate_credit_rates(250, 300, 250).is_err());
        assert!(validate_credit_rates(250, 300, 599).is_err());
    }

    #[test]
    fn accepts_cashout_min_credits_as_exact_multiple() {
        assert!(validate_credit_rates(250, 300, 600).is_ok());
        assert!(validate_credit_rates(250, 300, 300).is_ok());
    }
}
