//! Stripe Transfer retrieval and parsing for cashout webhook reconciliation.
//!
//! Thin transfer webhooks (`v1.transfer.created` / `v1.transfer.reversed`) carry
//! only the transfer id, so the full transfer is fetched here to recover the
//! `metadata.item_id` back-reference that maps it to a cashout request.

use super::{StripeService, STRIPE_API_BASE};

/// The subset of a Stripe Transfer needed to reconcile a cashout webhook: the
/// transfer id and the `metadata.item_id` back-reference recorded at creation.
#[derive(Debug, Clone, PartialEq)]
pub struct TransferDetails {
    pub id: String,
    pub item_id: Option<String>,
}

/// Parse a Stripe Transfer object into the minimal [`TransferDetails`] used to
/// reconcile a cashout webhook. Missing fields default to empty/`None` so a
/// partial payload is still parsed safely. Pure so it is unit-testable without
/// network access.
pub fn parse_transfer_details(transfer: &serde_json::Value) -> TransferDetails {
    TransferDetails {
        id: transfer
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        item_id: transfer
            .get("metadata")
            .and_then(|m| m.get("item_id"))
            .and_then(|v| v.as_str())
            .map(str::to_string),
    }
}

impl StripeService {
    /// Fetch a Transfer by id so a thin transfer webhook (which only carries the
    /// transfer id) can be reconciled against the originating cashout request via
    /// its `metadata.item_id` back-reference.
    pub async fn retrieve_transfer(&self, transfer_id: &str) -> Result<TransferDetails, String> {
        let response = self
            .client
            .get(format!("{STRIPE_API_BASE}/v1/transfers/{transfer_id}"))
            .bearer_auth(&self.secret_key)
            .send()
            .await
            .map_err(|e| format!("Stripe retrieve transfer failed: {e}"))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(format!(
                "Stripe retrieve transfer failed ({status}): {body}"
            ));
        }

        let transfer: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Stripe transfer response: {e}"))?;

        Ok(parse_transfer_details(&transfer))
    }
}
