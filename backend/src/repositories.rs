use diesel::{Connection, ExpressionMethods, PgConnection, QueryDsl, RunQueryDsl, SelectableHelper};
use diesel::result::Error;
use time::OffsetDateTime;

use crate::models::{Game, GameChangeset, GameVersion, NewGame};
use crate::schema::{game, game_history, game_version};

pub trait Repository<Entity, Changeset, PrimaryKey> {
    fn create(changeset: Changeset) -> Result<Entity, Error>;
    fn get(id: PrimaryKey) -> Result<Entity, Error>;
    fn update(self, changes: Changeset) -> Result<Entity, Error>;
    fn delete(self) -> Result<(), Error>;
}

impl Game {
    fn create_history(connection: &mut PgConnection) -> Result<i32, Error> {
        diesel::insert_into(game_history::table)
            .default_values()
            .returning(game_history::id)
            .get_result(connection)
    }

    fn create_version(history_id: i32, connection: &mut PgConnection) -> Result<GameVersion, Error> {
        diesel::insert_into(game_version::table)
            .values(game_version::history_id.eq(history_id))
            .returning(GameVersion::as_select())
            .get_result(connection)
    }

    fn create_entity(game: NewGame, connection: &mut PgConnection) -> Result<Game, Error> {
        diesel::insert_into(game::table)
            .values(game)
            .returning(Game::as_select())
            .get_result(connection)
    }

    fn get_version(game_version_id: i32, connection: &mut PgConnection) -> Result<GameVersion, Error> {
        game_version::table
            .filter(game_version::id.eq(game_version_id))
            .select(GameVersion::as_select())
            .get_result(connection)
    }

    fn update_version(game_version: GameVersion, connection: &mut PgConnection) -> Result<usize, Error> {
        diesel::update(game_version::table)
            .set(game_version)
            .execute(connection)
    }
}

impl Repository<Game, GameChangeset, i32> for Game {
    fn create(changeset: GameChangeset) -> Result<Game, Error> {
        let connection = &mut establish_db_connection();
        let history_id = Self::create_history(connection)?;
        let version = Self::create_version(history_id, connection)?;
        let new_game = NewGame::new(changeset, version.id);
        Self::create_entity(new_game, connection)
    }
    
    /// Gets the currently active `Game` for the given `game_id`.
    /// 
    /// **Note:** The `id` of the returned `Game` might be different from `game_id`.
    /// This is because this method will fetch the current version of the game that had `game_id` as its `id` anywhere in its history.
    fn get(game_id: i32) -> Result<Game, Error> {
        let connection = &mut establish_db_connection();
        
        connection.transaction(|conn| {
            let history_id = game_version::table
                .inner_join(game::table)
                .filter(game::id.eq(game_id))
                .select(game_version::history_id)
                .get_result::<i32>(conn)?;

            game_history::table
                .inner_join(
                    game_version::table
                        .inner_join(game::table))
                .filter(game_history::id.eq(history_id))
                .filter(game_version::deprecated_date.is_null())
                .select(Game::as_select())
                .get_result(conn)
        })
    }
    
    fn update(self, changes: GameChangeset) -> Result<Game, Error> {
        let connection = &mut establish_db_connection();
        
        connection.transaction(|conn| {
            let now = OffsetDateTime::now_utc();
            let mut prev_version = Self::get_version(self.version_id, conn)?;
            prev_version.deprecated_date = Some(now);
            let game_version = Self::create_version(prev_version.history_id, conn)?;
            _ = Self::update_version(prev_version, conn)?;
            let new_game = NewGame::new(changes, game_version.id);
            Self::create_entity(new_game, conn)
        })
    }
    
    fn delete(self) -> Result<(), Error> {
        let connection = &mut establish_db_connection();
        
        connection.transaction(|conn| {
            let mut game_version = Self::get_version(self.version_id, conn)?;
            game_version.deprecated_date = Some(OffsetDateTime::now_utc());
            _ = Self::update_version(game_version, conn)?;
            Ok(())
        })
    }
}

fn establish_db_connection() -> PgConnection {
    let database_url =
        std::env::var("DATABASE_URL").expect("Environment variable DATABASE_URL must be set!");
    
    PgConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {database_url}"))
}

#[cfg(test)]
mod tests {
    use crate::models::{Game, GameChangeset};
    use crate::repositories::Repository;

    #[test]
    fn test_create() {
        dotenvy::dotenv().ok();
        let game_name = String::from("Hades");
        
        let changeset = GameChangeset {
            name: game_name.clone()
        };
        
        let game = Game::create(changeset)
            .expect("Game should've been created");
        
        assert_eq!(game.name, game_name);
        let returned_game_id = game.id;
        
        let game = Game::get(returned_game_id)
            .expect("Game should've been in the repository");
        
        assert_eq!(game.name, game_name);
        assert_eq!(game.id, returned_game_id);
    }
}
