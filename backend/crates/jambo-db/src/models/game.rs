use super::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "games")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub status: super::GameStatus,
    pub bet: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub rank: Option<i32>,
    pub roll: i32,
    pub auto: bool,
    pub winner_id: Option<Uuid>,
    #[sea_orm(column_type = "JsonBinary")]
    pub player_positions: Value,
    pub current_winning_card: Option<i32>,
    pub current_winning_player_position: Option<i32>,
    pub creator_id: Option<Uuid>,
    pub game_mode: super::GameMode,
    pub max_players: i16,
    pub invite_expires_at: Option<DateTime<Utc>>,
    pub stall_warning_sent_at: Option<DateTime<Utc>>,
    pub game_run_id: Option<Uuid>,
    pub step_by_step: bool,
    #[sea_orm(column_type = "JsonBinary")]
    pub kicked_players: Value,
    /// Player id currently offered the special-card claim, while set no card
    /// may be played. Cleared once the player claims or declines.
    pub pending_claim_player_id: Option<Uuid>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::player::Entity",
        from = "Column::WinnerId",
        to = "super::player::Column::Id"
    )]
    Winner,
    #[sea_orm(
        belongs_to = "super::user::Entity",
        from = "Column::CreatorId",
        to = "super::user::Column::Id"
    )]
    Creator,
}

impl ActiveModelBehavior for ActiveModel {}
