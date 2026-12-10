use super::*;
use crate::models::PayoutMethod;
use sea_orm::{DatabaseBackend, MockDatabase, MockExecResult, TransactionTrait};

fn make_request(status: CashoutStatus) -> CashoutRequest {
    CashoutRequest {
        id: Uuid::now_v7(),
        user_id: Uuid::now_v7(),
        credits: 100,
        amount_eur_cents: 1_000,
        status,
        payout_method: PayoutMethod::StripeConnect,
        payout_destination: "acct_123".to_string(),
        payout_reference: None,
        admin_note: None,
        processed_by: None,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        processed_at: None,
    }
}

#[tokio::test]
async fn mark_paid_in_txn_succeeds_when_row_matches_expected_status() {
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_exec_results(vec![MockExecResult {
            last_insert_id: 0,
            rows_affected: 1,
        }])
        .into_connection();
    let repo = CashoutRepository::new(db.clone());
    let txn = db.begin().await.unwrap();

    let result = repo
        .mark_paid_in_txn(
            &txn,
            &make_request(CashoutStatus::Approved),
            "batch_1",
            "admin",
            CashoutStatus::Approved,
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn mark_paid_in_txn_errors_when_row_does_not_match_expected_status() {
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_exec_results(vec![MockExecResult {
            last_insert_id: 0,
            rows_affected: 0,
        }])
        .into_connection();
    let repo = CashoutRepository::new(db.clone());
    let txn = db.begin().await.unwrap();

    let result = repo
        .mark_paid_in_txn(
            &txn,
            &make_request(CashoutStatus::Processing),
            "batch_1",
            "stripe-webhook",
            CashoutStatus::Processing,
        )
        .await;

    assert!(matches!(result, Err(DbErr::Custom(_))));
}

#[tokio::test]
async fn mark_processing_in_txn_succeeds_when_row_updated() {
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_exec_results(vec![MockExecResult {
            last_insert_id: 0,
            rows_affected: 1,
        }])
        .into_connection();
    let repo = CashoutRepository::new(db.clone());
    let txn = db.begin().await.unwrap();

    let result = repo
        .mark_processing_in_txn(
            &txn,
            &make_request(CashoutStatus::Approved),
            "tr_1",
            "admin",
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn mark_processing_in_txn_errors_when_row_not_updated() {
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_exec_results(vec![MockExecResult {
            last_insert_id: 0,
            rows_affected: 0,
        }])
        .into_connection();
    let repo = CashoutRepository::new(db.clone());
    let txn = db.begin().await.unwrap();

    let result = repo
        .mark_processing_in_txn(
            &txn,
            &make_request(CashoutStatus::Approved),
            "tr_1",
            "admin",
        )
        .await;

    assert!(matches!(result, Err(DbErr::Custom(_))));
}

#[tokio::test]
async fn finalize_in_txn_succeeds_when_row_matches_source_status() {
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_exec_results(vec![
            MockExecResult {
                last_insert_id: 0,
                rows_affected: 1,
            },
            // unlock_user_in_txn
            MockExecResult {
                last_insert_id: 0,
                rows_affected: 1,
            },
        ])
        .into_connection();
    let repo = CashoutRepository::new(db.clone());
    let txn = db.begin().await.unwrap();

    let result = repo
        .finalize_in_txn(
            &txn,
            &make_request(CashoutStatus::Processing),
            CashoutStatus::Rejected,
            "stripe transfer failed",
            "stripe-webhook",
            &[CashoutStatus::Processing],
        )
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn finalize_in_txn_errors_when_row_does_not_match_source_status() {
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_exec_results(vec![MockExecResult {
            last_insert_id: 0,
            rows_affected: 0,
        }])
        .into_connection();
    let repo = CashoutRepository::new(db.clone());
    let txn = db.begin().await.unwrap();

    let result = repo
        .finalize_in_txn(
            &txn,
            &make_request(CashoutStatus::Paid),
            CashoutStatus::Rejected,
            "stripe transfer failed",
            "stripe-webhook",
            &[CashoutStatus::Processing],
        )
        .await;

    assert!(matches!(result, Err(DbErr::Custom(_))));
}
