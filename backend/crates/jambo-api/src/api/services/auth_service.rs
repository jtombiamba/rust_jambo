use std::sync::Arc;
use uuid::Uuid;

use crate::api::dto::auth::{
    AuthResponse, ChangeEmailRequest, ChangeEmailResponse, ChangeLanguageRequest,
    ChangeLanguageResponse, ChangePasswordRequest, ChangePasswordResponse, ForgotPasswordRequest,
    ForgotPasswordResponse, LoginRequest, RegisterRequest, ResetPasswordRequest,
    ResetPasswordResponse, UserInfo,
};
use crate::auth::config::AuthConfig;
use crate::auth::jwt;
use jambo_core::i18n::{Lang, Translator};
use jambo_core::password;
use jambo_db::traits::UserRepoTrait;
use jambo_mailer::{EmailJob, EmailQueue};

/// Trait seam for the auth service, enabling handler-level testing with a mock.
#[async_trait::async_trait]
pub trait AuthServiceTrait: Send + Sync {
    async fn register(
        &self,
        body: RegisterRequest,
        ip_hash: Option<String>,
        lang: Lang,
    ) -> Result<RegisterResult, AuthError>;

    async fn login(
        &self,
        body: LoginRequest,
        ip_hash: Option<String>,
        lang: Lang,
    ) -> Result<LoginResult, AuthError>;

    async fn forgot_password(
        &self,
        body: ForgotPasswordRequest,
        lang: Lang,
    ) -> ForgotPasswordResponse;

    async fn reset_password(
        &self,
        body: ResetPasswordRequest,
        lang: Lang,
    ) -> Result<ResetPasswordResponse, AuthError>;

    async fn change_password(
        &self,
        user_id: Uuid,
        body: ChangePasswordRequest,
        lang: Lang,
    ) -> Result<ChangePasswordResponse, AuthError>;

    async fn change_email(
        &self,
        user_id: Uuid,
        body: ChangeEmailRequest,
        lang: Lang,
    ) -> Result<ChangeEmailResponse, AuthError>;

    async fn set_language(
        &self,
        user_id: Uuid,
        body: ChangeLanguageRequest,
        lang: Lang,
    ) -> Result<ChangeLanguageResponse, AuthError>;

    async fn me(&self, user_id: Uuid) -> Result<UserInfo, AuthError>;
}

pub use jambo_core::error::auth::AuthError;

/// Map a persisted user row into the public [`UserInfo`] shape. Centralised so
/// every auth/account endpoint exposes the same fields (including the Stripe
/// Connect onboarding status) without duplicating the mapping.
pub(crate) fn user_info(user: &jambo_db::models::User) -> UserInfo {
    UserInfo {
        id: user.id,
        pseudo: user.pseudo.clone(),
        email: user.email.clone(),
        language: user.language.clone(),
        stripe_connect_account_status: user.stripe_connect_account_status.to_string(),
    }
}

pub struct RegisterResult {
    pub response: AuthResponse,
    pub token: String,
}

pub struct LoginResult {
    pub response: AuthResponse,
    pub token: String,
}

pub struct AuthService<R: UserRepoTrait> {
    pub(crate) repo: Arc<R>,
    config: AuthConfig,
    email_queue: EmailQueue,
    pub(crate) translator: Arc<Translator>,
}

impl<R: UserRepoTrait> AuthService<R> {
    pub fn new(
        repo: Arc<R>,
        config: AuthConfig,
        email_queue: EmailQueue,
        translator: Arc<Translator>,
    ) -> Self {
        Self {
            repo,
            config,
            email_queue,
            translator,
        }
    }

    pub async fn register(
        &self,
        body: RegisterRequest,
        ip_hash: Option<String>,
        lang: Lang,
    ) -> Result<RegisterResult, AuthError> {
        let t = |key: &str| self.translator.t(key, lang);

        if body.pseudo.trim().is_empty() {
            return Err(AuthError::Validation {
                key: "auth.pseudo_required",
                field: Some("pseudo".into()),
            });
        }

        let email = body.email.trim().to_lowercase();
        if email.is_empty() || !email.contains('@') {
            return Err(AuthError::Validation {
                key: "auth.email_invalid",
                field: Some("email".into()),
            });
        }

        if body.password.len() < 8 {
            return Err(AuthError::Validation {
                key: "auth.password_too_short",
                field: Some("password".into()),
            });
        }

        if body.password != body.password_confirm {
            return Err(AuthError::Validation {
                key: "auth.passwords_not_match",
                field: Some("password_confirm".into()),
            });
        }

        let existing_email = self.repo.find_by_email(&email).await.map_err(|e| {
            tracing::error!("Database error checking email: {}", e);
            AuthError::Internal {
                detail: "database error checking email".into(),
            }
        })?;

        if existing_email.is_some() {
            return Err(AuthError::Conflict {
                key: "auth.email_in_use",
                field: Some("email".into()),
            });
        }

        let existing_pseudo = self
            .repo
            .find_by_pseudo(body.pseudo.trim())
            .await
            .map_err(|e| {
                tracing::error!("Database error checking pseudo: {}", e);
                AuthError::Internal {
                    detail: "database error checking pseudo".into(),
                }
            })?;

        if existing_pseudo.is_some() {
            return Err(AuthError::Conflict {
                key: "auth.pseudo_taken",
                field: Some("pseudo".into()),
            });
        }

        let password_hash = password::hash_password(&body.password).map_err(|e| {
            tracing::error!("Password hashing failed: {}", e);
            AuthError::Internal {
                detail: "password hashing failed".into(),
            }
        })?;

        let (user, _profile) = self
            .repo
            .create_user_with_profile(
                body.pseudo.trim(),
                &email,
                &password_hash,
                ip_hash.as_deref(),
            )
            .await
            .map_err(|e| {
                tracing::error!("Failed to create user: {}", e);
                AuthError::Internal {
                    detail: "failed to create user".into(),
                }
            })?;

        let token = jwt::generate_token(user.id, &user.pseudo, &self.config).map_err(|e| {
            tracing::error!("JWT generation failed: {}", e);
            AuthError::Internal {
                detail: "jwt generation failed".into(),
            }
        })?;

        Ok(RegisterResult {
            token,
            response: AuthResponse {
                success: true,
                message: t("auth.account_created"),
                user: Some(user_info(&user)),
            },
        })
    }

    pub async fn login(
        &self,
        body: LoginRequest,
        ip_hash: Option<String>,
        lang: Lang,
    ) -> Result<LoginResult, AuthError> {
        let t = |key: &str| self.translator.t(key, lang);
        let email = body.email.trim().to_lowercase();

        let user = self.repo.find_by_email(&email).await.map_err(|e| {
            tracing::error!("Database error during login: {}", e);
            AuthError::Internal {
                detail: "database error during login".into(),
            }
        })?;

        let user = match user {
            Some(u) => u,
            None => {
                return Err(AuthError::Unauthorized {
                    key: "auth.invalid_credentials",
                });
            }
        };

        let valid =
            password::verify_password(&body.password, &user.password_hash).map_err(|e| {
                tracing::error!("Password verification error: {}", e);
                AuthError::Internal {
                    detail: "password verification error".into(),
                }
            })?;

        if !valid {
            return Err(AuthError::Unauthorized {
                key: "auth.invalid_credentials",
            });
        }

        if user.deleted_at.is_some() {
            return Err(AuthError::Unauthorized {
                key: "auth.account_deleted",
            });
        }

        if let Some(ref hash) = ip_hash {
            if let Err(e) = self.repo.update_last_ip_hash(user.id, hash).await {
                tracing::warn!("Failed to update IP hash on login: {}", e);
            }
        }

        let token = jwt::generate_token(user.id, &user.pseudo, &self.config).map_err(|e| {
            tracing::error!("JWT generation failed: {}", e);
            AuthError::Internal {
                detail: "jwt generation failed".into(),
            }
        })?;

        Ok(LoginResult {
            token,
            response: AuthResponse {
                success: true,
                message: t("auth.logged_in"),
                user: Some(user_info(&user)),
            },
        })
    }

    pub async fn forgot_password(
        &self,
        body: ForgotPasswordRequest,
        lang: Lang,
    ) -> ForgotPasswordResponse {
        let email = body.email.trim().to_lowercase();

        if !email.is_empty() {
            if let Ok(Some(user)) = self.repo.find_by_email(&email).await {
                if let Ok(token) = jwt::generate_reset_token(&email, &self.config) {
                    let reset_link = format!(
                        "{}/password-reset?token={}",
                        self.config.frontend_url, token
                    );

                    let user_lang = Lang::parse(&user.language).unwrap_or(Lang::En);
                    tracing::info!("Enqueue password reset link for {}", email);
                    self.email_queue.enqueue(EmailJob::PasswordReset {
                        to_email: email.clone(),
                        reset_link,
                        lang: user_lang,
                    });
                }
            }
        }

        let message = self.translator.t("password.forgot", lang);
        ForgotPasswordResponse {
            success: true,
            message: message.replace("{email}", &email),
        }
    }

    pub async fn reset_password(
        &self,
        body: ResetPasswordRequest,
        lang: Lang,
    ) -> Result<ResetPasswordResponse, AuthError> {
        let t = |key: &str| self.translator.t(key, lang);

        if body.password.len() < 8 {
            return Err(AuthError::Validation {
                key: "auth.password_too_short",
                field: Some("password".into()),
            });
        }

        if body.password != body.password_confirm {
            return Err(AuthError::Validation {
                key: "auth.passwords_not_match",
                field: Some("password_confirm".into()),
            });
        }

        let reset_claims = jwt::validate_reset_token(&body.token, &self.config).map_err(|e| {
            tracing::info!("Invalid reset token: {}", e);
            AuthError::Unauthorized {
                key: "password.reset_link_expired",
            }
        })?;

        let user = self
            .repo
            .find_by_email(&reset_claims.email)
            .await
            .map_err(|e| {
                tracing::error!("Database error during password reset: {}", e);
                AuthError::Internal {
                    detail: "database error during password reset".into(),
                }
            })?;

        let user = user.ok_or(AuthError::Unauthorized {
            key: "password.reset_link_expired",
        })?;

        let password_hash = password::hash_password(&body.password).map_err(|e| {
            tracing::error!("Password hashing failed: {}", e);
            AuthError::Internal {
                detail: "password hashing failed".into(),
            }
        })?;

        self.repo
            .update_password_hash(user.id, &password_hash)
            .await
            .map_err(|e| {
                tracing::error!("Failed to update password: {}", e);
                AuthError::Internal {
                    detail: "failed to update password".into(),
                }
            })?;

        Ok(ResetPasswordResponse {
            success: true,
            message: t("password.reset_success"),
        })
    }

    pub async fn me(&self, user_id: Uuid) -> Result<UserInfo, AuthError> {
        let user = self.repo.find_by_id(user_id).await.map_err(|e| {
            tracing::error!("Database error fetching user: {}", e);
            AuthError::Internal {
                detail: "database error fetching user".into(),
            }
        })?;

        match user {
            Some(u) => Ok(user_info(&u)),
            None => Err(AuthError::NotFound {
                key: "auth.user_not_found",
            }),
        }
    }
}

#[async_trait::async_trait]
impl<R: UserRepoTrait> AuthServiceTrait for AuthService<R> {
    async fn register(
        &self,
        body: RegisterRequest,
        ip_hash: Option<String>,
        lang: Lang,
    ) -> Result<RegisterResult, AuthError> {
        AuthService::register(self, body, ip_hash, lang).await
    }

    async fn login(
        &self,
        body: LoginRequest,
        ip_hash: Option<String>,
        lang: Lang,
    ) -> Result<LoginResult, AuthError> {
        AuthService::login(self, body, ip_hash, lang).await
    }

    async fn forgot_password(
        &self,
        body: ForgotPasswordRequest,
        lang: Lang,
    ) -> ForgotPasswordResponse {
        AuthService::forgot_password(self, body, lang).await
    }

    async fn reset_password(
        &self,
        body: ResetPasswordRequest,
        lang: Lang,
    ) -> Result<ResetPasswordResponse, AuthError> {
        AuthService::reset_password(self, body, lang).await
    }

    async fn change_password(
        &self,
        user_id: Uuid,
        body: ChangePasswordRequest,
        lang: Lang,
    ) -> Result<ChangePasswordResponse, AuthError> {
        AuthService::change_password(self, user_id, body, lang).await
    }

    async fn change_email(
        &self,
        user_id: Uuid,
        body: ChangeEmailRequest,
        lang: Lang,
    ) -> Result<ChangeEmailResponse, AuthError> {
        AuthService::change_email(self, user_id, body, lang).await
    }

    async fn set_language(
        &self,
        user_id: Uuid,
        body: ChangeLanguageRequest,
        lang: Lang,
    ) -> Result<ChangeLanguageResponse, AuthError> {
        AuthService::set_language(self, user_id, body, lang).await
    }

    async fn me(&self, user_id: Uuid) -> Result<UserInfo, AuthError> {
        AuthService::me(self, user_id).await
    }
}
