//! Checkout session webhook reconciliation (topup / unfreeze).
//!
//! Handles `checkout.session.completed` events in both the snapshot and thin
//! event formats: the full session is resolved (from `data.object` or fetched
//! via `related_object.id`), and the payment is finalized once
//! `payment_status` is `paid`.

use actix_web::web;
use uuid::Uuid;

use crate::api::topup::finalize_topup;
use crate::api::unfreeze::finalize_unfreeze;
use jambo_core::payment::stripe::parse_checkout_session_details;
use jambo_core::payment::{CheckoutSessionDetails, PaymentServiceTrait};
use jambo_domain::messaging::RedisClient;

use super::{classify_app_error, WebhookError};

/// Stripe Checkout metadata keys used to resolve a completed session without a
/// Redis or database lookup.
pub(crate) const META_KIND: &str = "kind";
pub(crate) const META_AMOUNT_CENTS: &str = "amount_eur_cents";
pub(crate) const META_CREDITS: &str = "credits";
pub(crate) const META_VALUE_TOPUP: &str = "topup";
pub(crate) const META_VALUE_UNFREEZE: &str = "unfreeze";

/// Resolve the full Checkout Session object for a `checkout.session.completed`
/// webhook. Snapshot events carry the full object in `data.object`; thin events
/// (`v1.checkout.session.completed`) carry only the session id in
/// `related_object.id`, so the session is fetched from Stripe.
async fn resolve_checkout_session(
    event: &serde_json::Value,
    payment_service: &dyn PaymentServiceTrait,
) -> Result<CheckoutSessionDetails, WebhookError> {
    if let Some(object) = event.get("data").and_then(|d| d.get("object")) {
        return Ok(parse_checkout_session_details(object));
    }

    let session_id = event
        .get("related_object")
        .and_then(|o| o.get("id"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            WebhookError::Permanent(
                "checkout session event missing data.object and related_object.id".to_string(),
            )
        })?;

    payment_service
        .retrieve_checkout_session(session_id)
        .await
        .map_err(WebhookError::Transient)
}

pub(crate) async fn handle_checkout_completed(
    event: &serde_json::Value,
    db: &web::Data<sea_orm::DatabaseConnection>,
    mut redis: Option<RedisClient>,
    payment_service: &dyn PaymentServiceTrait,
) -> Result<(), WebhookError> {
    let session = resolve_checkout_session(event, payment_service).await?;

    if session.payment_status.as_deref() != Some("paid") {
        tracing::warn!(
            session = %session.id,
            payment_status = ?session.payment_status,
            "checkout session not paid; skipping finalization"
        );
        return Ok(());
    }

    let order_id = session.id;

    let user_id_str = session
        .client_reference_id
        .ok_or_else(|| WebhookError::Permanent("missing client_reference_id".to_string()))?;
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|e| WebhookError::Permanent(format!("invalid client_reference_id: {e}")))?;

    let metadata = session.metadata;
    let kind = metadata
        .get(META_KIND)
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let amount_eur_cents = metadata
        .get(META_AMOUNT_CENTS)
        .and_then(|v| v.as_str())
        .and_then(|v| v.parse::<i32>().ok())
        .ok_or_else(|| WebhookError::Permanent("missing metadata amount_eur_cents".to_string()))?;
    let credits = metadata
        .get(META_CREDITS)
        .and_then(|v| v.as_str())
        .and_then(|v| v.parse::<i32>().ok())
        .ok_or_else(|| WebhookError::Permanent("missing metadata credits".to_string()))?;

    match kind {
        META_VALUE_TOPUP => {
            let redis_key = format!("topup_capture:{user_id}:{order_id}");
            finalize_topup(
                db,
                redis.as_mut(),
                &redis_key,
                user_id,
                &order_id,
                credits,
                amount_eur_cents,
            )
            .await
            .map_err(classify_app_error)?;
        }
        META_VALUE_UNFREEZE => {
            finalize_unfreeze(user_id, db, credits, amount_eur_cents)
                .await
                .map_err(classify_app_error)?;
        }
        other => {
            tracing::warn!(session = %order_id, kind = %other, "unknown checkout metadata kind");
        }
    }

    Ok(())
}
