use sea_orm::{DatabaseConnection, DbErr};
use uuid::Uuid;

use crate::models::{CashoutRequest, CashoutStatus, PayoutMethod};
use crate::traits::{CashoutRepoTrait, CashoutRequestError};

mod read;
mod reconciliation;
#[cfg(test)]
mod tests;
mod write;

#[derive(Debug, Clone)]
pub struct CashoutRepository {
    pub(crate) connection: DatabaseConnection,
}

/// Broad search filter for listing cashout requests. Every field is optional:
/// a `None` field (or `false` flag) is ignored, so an empty filter returns all
/// rows. Date bounds are inclusive (`gte`/`lte`).
#[derive(Debug, Clone, Default)]
pub struct CashoutListFilter {
    pub status: Option<CashoutStatus>,
    pub user_id: Option<Uuid>,
    pub created_at_gte: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at_lte: Option<chrono::DateTime<chrono::Utc>>,
    pub processed_at_gte: Option<chrono::DateTime<chrono::Utc>>,
    pub processed_at_lte: Option<chrono::DateTime<chrono::Utc>>,
    pub processed_at_not_null: bool,
    pub processed_at_is_null: bool,
}

#[allow(dead_code)]
impl CashoutRepository {
    pub fn new(connection: DatabaseConnection) -> Self {
        Self { connection }
    }
}

#[async_trait::async_trait]
#[allow(dead_code)]
impl CashoutRepoTrait for CashoutRepository {
    async fn list_paginated(
        &self,
        user_id: Uuid,
        page: u64,
        per_page: u64,
    ) -> Result<(Vec<CashoutRequest>, u64), DbErr> {
        self.list_paginated(None, Some(user_id), page, per_page)
            .await
    }

    async fn request(
        &self,
        user_id: Uuid,
        credits: i32,
        amount_eur_cents: i32,
        payout_method: PayoutMethod,
        payout_destination: &str,
    ) -> Result<CashoutRequest, CashoutRequestError> {
        self.request(
            user_id,
            credits,
            amount_eur_cents,
            payout_method,
            payout_destination,
        )
        .await
    }
}
