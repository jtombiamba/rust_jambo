use super::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "game_run_events")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: Uuid,
    pub game_run_id: Uuid,
    pub user_id: Option<Uuid>,
    pub event_type: String,
    pub data: Option<String>,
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
}

impl ActiveModelBehavior for ActiveModel {}
