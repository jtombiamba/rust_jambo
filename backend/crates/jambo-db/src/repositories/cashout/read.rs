use sea_orm::{
    ColumnTrait, DbErr, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect,
};
use uuid::Uuid;

use crate::models::{cashout_request, CashoutRequest, CashoutStatus};
use crate::repositories::cashout::{CashoutListFilter, CashoutRepository};

#[allow(dead_code)]
impl CashoutRepository {
    #[tracing::instrument(skip(self), fields(db.statement, db.rows_affected))]
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<CashoutRequest>, DbErr> {
        cashout_request::Entity::find_by_id(id)
            .one(&self.connection)
            .await
    }

    #[tracing::instrument(skip(txn), fields(db.statement, db.rows_affected))]
    pub async fn find_by_id_in_txn(
        &self,
        txn: &sea_orm::DatabaseTransaction,
        id: Uuid,
    ) -> Result<Option<CashoutRequest>, DbErr> {
        cashout_request::Entity::find_by_id(id).one(txn).await
    }

    #[tracing::instrument(skip(self), fields(db.statement, db.rows_affected))]
    pub async fn list_paginated(
        &self,
        status: Option<CashoutStatus>,
        user_id: Option<Uuid>,
        page: u64,
        per_page: u64,
    ) -> Result<(Vec<CashoutRequest>, u64), DbErr> {
        self.list_filtered(
            &CashoutListFilter {
                status,
                user_id,
                ..Default::default()
            },
            page,
            per_page,
        )
        .await
    }

    #[tracing::instrument(skip(self), fields(db.statement, db.rows_affected))]
    pub async fn list_filtered(
        &self,
        filter: &CashoutListFilter,
        page: u64,
        per_page: u64,
    ) -> Result<(Vec<CashoutRequest>, u64), DbErr> {
        let mut query = cashout_request::Entity::find();
        if let Some(status) = filter.status {
            query = query.filter(cashout_request::Column::Status.eq(status));
        }
        if let Some(user_id) = filter.user_id {
            query = query.filter(cashout_request::Column::UserId.eq(user_id));
        }
        if let Some(gte) = filter.created_at_gte {
            query = query.filter(cashout_request::Column::CreatedAt.gte(gte));
        }
        if let Some(lte) = filter.created_at_lte {
            query = query.filter(cashout_request::Column::CreatedAt.lte(lte));
        }
        if let Some(gte) = filter.processed_at_gte {
            query = query.filter(cashout_request::Column::ProcessedAt.gte(gte));
        }
        if let Some(lte) = filter.processed_at_lte {
            query = query.filter(cashout_request::Column::ProcessedAt.lte(lte));
        }
        if filter.processed_at_not_null {
            query = query.filter(cashout_request::Column::ProcessedAt.is_not_null());
        }
        if filter.processed_at_is_null {
            query = query.filter(cashout_request::Column::ProcessedAt.is_null());
        }

        let total = query.clone().count(&self.connection).await?;
        let offset = page.saturating_sub(1) * per_page;
        let items = query
            .order_by_desc(cashout_request::Column::CreatedAt)
            .offset(offset)
            .limit(per_page)
            .all(&self.connection)
            .await?;

        Ok((items, total))
    }

    #[tracing::instrument(skip(self), fields(db.statement, db.rows_affected))]
    pub async fn list_requested_older_than(
        &self,
        cutoff: chrono::DateTime<chrono::Utc>,
    ) -> Result<Vec<CashoutRequest>, DbErr> {
        cashout_request::Entity::find()
            .filter(cashout_request::Column::Status.eq(CashoutStatus::Requested))
            .filter(cashout_request::Column::CreatedAt.lte(cutoff))
            .all(&self.connection)
            .await
    }
}
