use super::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "game_run_players")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub game_run_id: Uuid,
    pub user_id: Uuid,
    pub position: i32,
    pub provisioned_credits: i32,
    pub kicked: bool,
    pub joined_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::game_run::Entity",
        from = "Column::GameRunId",
        to = "super::game_run::Column::Id"
    )]
    GameRun,
    #[sea_orm(
        belongs_to = "super::user::Entity",
        from = "Column::UserId",
        to = "super::user::Column::Id"
    )]
    User,
}

impl ActiveModelBehavior for ActiveModel {}
