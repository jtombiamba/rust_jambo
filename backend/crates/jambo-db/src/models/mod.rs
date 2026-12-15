use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use sea_orm::DeriveActiveEnum;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

pub mod enums;
pub use enums::{GameMode, GameStatus, InviteStatus, PlayerType, RunStatus};

pub mod game;
pub mod game_card;
pub mod game_invite;
pub mod game_run;
pub mod game_run_event;
pub mod game_run_game;
pub mod game_run_player;
pub mod player;
pub mod player_profile;
pub mod room;
pub mod room_member;
pub mod user;

mod cashout;
pub use cashout::{admin_key, cashout_request, CashoutStatus, PayoutMethod};
pub use cashout::{evaluate_account_status, ConnectAccountStatus};
mod topup;
pub use topup::{topup_transaction, TopupTransactionKind};

// Re-export the Model types as the original names for convenience
pub use cashout::admin_key::Model as AdminKey;
pub use cashout::cashout_request::Model as CashoutRequest;
pub use game::Model as Game;
pub use game_card::Model as GameCard;
pub use game_run::Model as GameRun;
pub use game_run_event::Model as GameRunEvent;
pub use game_run_game::Model as GameRunGame;
pub use game_run_player::Model as GameRunPlayer;
pub use player::Model as Player;
pub use player_profile::Model as PlayerProfile;
pub use room::Model as Room;
pub use room_member::Model as RoomMember;
pub use topup::topup_transaction::Model as TopupTransaction;
pub use user::Model as User;

#[cfg(test)]
mod run_status_schema_tests {
    use super::RunStatus;
    use utoipa::PartialSchema;

    #[test]
    fn run_status_schema_matches_serialized_values() {
        let schema = RunStatus::schema();
        let json = serde_json::to_value(&schema).expect("schema must serialize");
        assert_eq!(json["type"], "string");
        assert_eq!(
            json["enum"],
            serde_json::json!(["active", "cancelled", "completed"])
        );
    }
}
