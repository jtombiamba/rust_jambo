//! Stripe Checkout Session retrieval and parsing for topup/unfreeze webhook
//! reconciliation.
//!
//! Thin checkout webhooks (`v1.checkout.session.completed`) carry only the
//! session id, so the full session is fetched here to recover the
//! `client_reference_id`, `payment_status` and `metadata` that map it back to a
//! user and the credit/amount resolution recorded at creation.

use super::{StripeService, STRIPE_API_BASE};

/// The subset of a Stripe Checkout Session needed to finalize a topup/unfreeze
/// webhook: the session id, the `client_reference_id` (user id), the
/// `payment_status` gate and the metadata that carries the payment kind, amount
/// and credits.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckoutSessionDetails {
    pub id: String,
    pub client_reference_id: Option<String>,
    pub payment_status: Option<String>,
    pub metadata: serde_json::Value,
}

/// Parse a Stripe Checkout Session object into the minimal
/// [`CheckoutSessionDetails`] used to finalize a payment webhook. Missing
/// fields default to empty/`None` so a partial payload is still parsed safely.
/// Pure so it is unit-testable without network access.
pub fn parse_checkout_session_details(session: &serde_json::Value) -> CheckoutSessionDetails {
    CheckoutSessionDetails {
        id: session
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        client_reference_id: session
            .get("client_reference_id")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        payment_status: session
            .get("payment_status")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        metadata: session
            .get("metadata")
            .cloned()
            .unwrap_or_else(|| serde_json::Value::Object(serde_json::Map::new())),
    }
}

impl StripeService {
    /// Fetch a Checkout Session by id so a thin checkout webhook (which only
    /// carries the session id) can be finalized via its `client_reference_id`
    /// and metadata back-references.
    pub async fn retrieve_checkout_session(
        &self,
        session_id: &str,
    ) -> Result<CheckoutSessionDetails, String> {
        let response = self
            .client
            .get(format!(
                "{STRIPE_API_BASE}/v1/checkout/sessions/{session_id}"
            ))
            .bearer_auth(&self.secret_key)
            .send()
            .await
            .map_err(|e| format!("Stripe retrieve checkout session failed: {e}"))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(format!(
                "Stripe retrieve checkout session failed ({status}): {body}"
            ));
        }

        let session: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Stripe checkout session response: {e}"))?;

        Ok(parse_checkout_session_details(&session))
    }
}
