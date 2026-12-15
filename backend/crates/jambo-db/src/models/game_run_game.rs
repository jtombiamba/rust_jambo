use super::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "game_run_games")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub game_run_id: Uuid,
    pub game_id: Uuid,
    pub game_index: i32,
    pub status: super::RunStatus,
    pub created_at: DateTime<Utc>,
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
        belongs_to = "super::game::Entity",
        from = "Column::GameId",
        to = "super::game::Column::Id"
    )]
    Game,
}

impl ActiveModelBehavior for ActiveModel {}
