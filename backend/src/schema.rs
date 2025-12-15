// @generated automatically by Diesel CLI.

diesel::table! {
    game (id) {
        id -> Int4,
        version_id -> Int4,
        name -> Varchar,
    }
}

diesel::table! {
    game_history (id) {
        id -> Int4,
    }
}

diesel::table! {
    game_version (id) {
        id -> Int4,
        history_id -> Int4,
        created_date -> Timestamptz,
        deprecated_date -> Nullable<Timestamptz>,
    }
}

diesel::table! {
    order_histories (id) {
        id -> Int4,
    }
}

diesel::table! {
    store (id) {
        id -> Int4,
        version_id -> Int4,
        name -> Varchar,
    }
}

diesel::table! {
    store_history (id) {
        id -> Int4,
    }
}

diesel::table! {
    store_version (id) {
        id -> Int4,
        history_id -> Int4,
        created_date -> Timestamptz,
        deprecated_date -> Nullable<Timestamptz>,
    }
}

diesel::joinable!(game -> game_version (version_id));
diesel::joinable!(game_version -> game_history (history_id));
diesel::joinable!(store -> store_version (version_id));
diesel::joinable!(store_version -> store_history (history_id));

diesel::allow_tables_to_appear_in_same_query!(
    game,
    game_history,
    game_version,
    order_histories,
    store,
    store_history,
    store_version,
);
