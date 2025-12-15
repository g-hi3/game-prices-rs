use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::schema::*;

#[derive(Queryable, Selectable)]
#[diesel(table_name = game_history)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct GameHistory {
    pub id: i32,
}

#[derive(Insertable)]
#[diesel(table_name = game_history)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewGameHistory {
    pub id: i32,
}

#[derive(Queryable, AsChangeset, Selectable)]
#[diesel(table_name = game_version)]
#[diesel(belongs_to(GameHistory))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct GameVersion {
    pub id: i32,
    pub history_id: i32,
    pub created_date: OffsetDateTime,
    pub deprecated_date: Option<OffsetDateTime>,
}

#[derive(Insertable)]
#[diesel(table_name = game_version)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewGameVersion {
    pub id: i32,
    pub history_id: i32,
}

// TODO: How about deriving traits to more models:
//       * Game: Serialize, Deserialize(?), Queryable, Selectable, Identifiable
//       * NewGame: Deserialize, Insertable
//       * GameChangeset: Deserialize(?), Changeset
#[derive(Serialize, Deserialize, Queryable, Selectable, Identifiable)]
#[diesel(table_name = game)]
#[diesel(belongs_to(GameVersion))]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Game {
    pub id: i32,
    pub version_id: i32,
    pub name: String,
}

#[derive(Insertable)]
#[diesel(table_name = game)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct GameChangeset {
    pub name: String,
}

#[derive(Deserialize, Insertable)]
#[diesel(table_name = game)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct NewGame {
    pub name: String,
    pub version_id: i32,
}

impl NewGame {
    pub fn new(changeset: GameChangeset, version_id: i32) -> Self {
        NewGame {
            name: changeset.name,
            version_id,
        }
    }
}
