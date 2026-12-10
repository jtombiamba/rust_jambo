use crate::api::cashout::{list_cashouts, request_cashout};
use crate::api::services::cashout_service::CashoutServiceTrait;
use crate::auth::extractors::AuthenticatedUser;
use crate::test_helpers::MockCashoutService;
use actix_web::{test, web, App, HttpMessage};
use jambo_core::config::Config;
use jambo_core::error::AppError;
use jambo_db::models::User;
use jambo_mailer::{EmailJob, EmailQueue};
use sea_orm::{DatabaseBackend, MockDatabase};
use std::sync::Arc;
use uuid::Uuid;

fn authenticated_user() -> AuthenticatedUser {
    AuthenticatedUser {
        user_id: Uuid::new_v4(),
        pseudo: "TestPlayer".to_string(),
    }
}

fn make_user(user_id: Uuid) -> User {
    let now = chrono::Utc::now();
    User {
        id: user_id,
        pseudo: "alice".to_string(),
        email: "a@b.co".to_string(),
        password_hash: "hash".to_string(),
        last_ip_hash: None,
        language: "en".to_string(),
        stripe_connect_account_id: None,
        stripe_connect_account_status: jambo_db::models::ConnectAccountStatus::NotCreated,
        created_at: now,
        updated_at: now,
        deletion_requested_at: None,
        deleted_at: None,
    }
}

fn make_user_with_connect(
    user_id: Uuid,
    account_id: Option<&str>,
    status: jambo_db::models::ConnectAccountStatus,
) -> User {
    let mut user = make_user(user_id);
    user.stripe_connect_account_id = account_id.map(String::from);
    user.stripe_connect_account_status = status;
    user
}

async fn make_cashout_app_with_db(
    mock: Arc<dyn CashoutServiceTrait>,
    db: sea_orm::DatabaseConnection,
) -> impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
> {
    let email_queue = EmailQueue::channel().0;
    test::init_service(
        App::new()
            .app_data(web::Data::new(mock))
            .app_data(web::Data::new(email_queue))
            .app_data(web::Data::new(Config::default()))
            .app_data(web::Data::new(db))
            .service(
                web::resource("/cashout")
                    .route(web::post().to(request_cashout))
                    .route(web::get().to(list_cashouts)),
            ),
    )
    .await
}

async fn make_cashout_app(
    mock: Arc<dyn CashoutServiceTrait>,
) -> impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
> {
    let email_queue = EmailQueue::channel().0;
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results(vec![Vec::<User>::new()])
        .into_connection();
    test::init_service(
        App::new()
            .app_data(web::Data::new(mock))
            .app_data(web::Data::new(email_queue))
            .app_data(web::Data::new(Config::default()))
            .app_data(web::Data::new(db))
            .service(
                web::resource("/cashout")
                    .route(web::post().to(request_cashout))
                    .route(web::get().to(list_cashouts)),
            ),
    )
    .await
}

#[actix_web::test]
async fn request_cashout_success() {
    let app = make_cashout_app(Arc::new(MockCashoutService::new())).await;
    let user = authenticated_user();
    let req = test::TestRequest::post()
        .uri("/cashout")
        .set_json(serde_json::json!({ "credits": 250, "payout_method": "paypal_email", "payout_destination": "a@b.co" }))
        .to_request();
    req.extensions_mut().insert(user);
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["credits"], 250);
}

#[actix_web::test]
async fn request_cashout_forbidden_returns_error() {
    let mock = Arc::new(MockCashoutService::new());
    mock.set_request_result(Err(AppError::Forbidden("cashout.unavailable")));
    let app = make_cashout_app(mock).await;
    let user = authenticated_user();
    let req = test::TestRequest::post()
        .uri("/cashout")
        .set_json(serde_json::json!({ "credits": 250, "payout_method": "paypal_email", "payout_destination": "a@b.co" }))
        .to_request();
    req.extensions_mut().insert(user);
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 403);
}

#[actix_web::test]
async fn list_cashouts_success() {
    let app = make_cashout_app(Arc::new(MockCashoutService::new())).await;
    let user = authenticated_user();
    let req = test::TestRequest::get()
        .uri("/cashout?page=1&per_page=10")
        .to_request();
    req.extensions_mut().insert(user);
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["total"], 0);
}

#[actix_web::test]
async fn request_cashout_success_enqueues_confirmation_email() {
    let user = authenticated_user();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results(vec![vec![make_user(user.user_id)]])
        .into_connection();
    let (email_queue, mut rx) = EmailQueue::channel();
    let app = actix_web::test::init_service(
        App::new()
            .app_data(web::Data::new(
                Arc::new(MockCashoutService::new()) as Arc<dyn CashoutServiceTrait>
            ))
            .app_data(web::Data::new(email_queue))
            .app_data(web::Data::new(Config::default()))
            .app_data(web::Data::new(db))
            .service(web::resource("/cashout").route(web::post().to(request_cashout))),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/cashout")
        .set_json(serde_json::json!({ "credits": 250, "payout_method": "paypal_email", "payout_destination": "a@b.co" }))
        .to_request();
    req.extensions_mut().insert(user.clone());
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let job = rx
        .try_recv()
        .expect("expected a cashout confirmation email to be enqueued");
    match job {
        EmailJob::CashoutRequested {
            to_email,
            credits,
            payout_destination,
            ..
        } => {
            assert_eq!(to_email, "a@b.co");
            assert_eq!(credits, 250);
            assert_eq!(payout_destination, "a@b.co");
        }
        other => panic!("expected CashoutRequested job, got {:?}", other),
    }
}

#[actix_web::test]
async fn request_cashout_enqueues_admin_alert() {
    let user = authenticated_user();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results(vec![vec![make_user(user.user_id)]])
        .into_connection();
    let (email_queue, mut rx) = EmailQueue::channel();
    let mut config = Config::default();
    config.cashout_admin_email = "admin@example.com".to_string();
    let app = actix_web::test::init_service(
        App::new()
            .app_data(web::Data::new(
                Arc::new(MockCashoutService::new()) as Arc<dyn CashoutServiceTrait>
            ))
            .app_data(web::Data::new(email_queue))
            .app_data(web::Data::new(config))
            .app_data(web::Data::new(db))
            .service(web::resource("/cashout").route(web::post().to(request_cashout))),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/cashout")
        .set_json(serde_json::json!({ "credits": 250, "payout_method": "paypal_email", "payout_destination": "a@b.co" }))
        .to_request();
    req.extensions_mut().insert(user.clone());
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let confirmation = rx.try_recv().expect("confirmation email enqueued");
    assert!(matches!(confirmation, EmailJob::CashoutRequested { .. }));

    let admin_alert = rx.try_recv().expect("admin alert enqueued");
    match admin_alert {
        EmailJob::CashoutAdminAlert {
            to_email,
            pseudo,
            email,
            credits,
            ..
        } => {
            assert_eq!(to_email, "admin@example.com");
            assert_eq!(pseudo, "alice");
            assert_eq!(email, "a@b.co");
            assert_eq!(credits, 250);
        }
        other => panic!("expected CashoutAdminAlert job, got {:?}", other),
    }
}

#[actix_web::test]
async fn request_cashout_stripe_connect_without_account_fails_fast() {
    let user = authenticated_user();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results(vec![vec![make_user(user.user_id)]])
        .into_connection();
    let app = make_cashout_app_with_db(Arc::new(MockCashoutService::new()), db).await;

    let req = test::TestRequest::post()
        .uri("/cashout")
        .set_json(serde_json::json!({
            "credits": 250,
            "payout_method": "stripe_connect",
            "payout_destination": ""
        }))
        .to_request();
    req.extensions_mut().insert(user);
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["code"], "cashout.connect_bank_first");
    assert_eq!(
        body["error"],
        "Please connect your bank account via Stripe before requesting a cashout"
    );
}

#[actix_web::test]
async fn request_cashout_stripe_connect_unverified_account_fails_fast() {
    let user = authenticated_user();
    let db = MockDatabase::new(DatabaseBackend::Postgres)
        .append_query_results(vec![vec![make_user_with_connect(
            user.user_id,
            Some("acct_123"),
            jambo_db::models::ConnectAccountStatus::OnboardingStarted,
        )]])
        .into_connection();
    let app = make_cashout_app_with_db(Arc::new(MockCashoutService::new()), db).await;

    let req = test::TestRequest::post()
        .uri("/cashout")
        .set_json(serde_json::json!({
            "credits": 250,
            "payout_method": "stripe_connect",
            "payout_destination": ""
        }))
        .to_request();
    req.extensions_mut().insert(user);
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["code"], "cashout.connect_verification_pending");
}
