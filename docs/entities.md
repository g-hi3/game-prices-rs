# Entities

## Table of Contents

* [Games](#games)

## Games

A `game` record contains information about a game.

* `id`: the primary key for this record
* `version_id`: references the version data of this record
* `name`: the human-recognizable name of this game

Each `game` record has an associated `game_version` record.
A `game_version` represents a period in history where the associated `game` is active.

* `id`: the primary key for this record
* `history_id`: references the history of the associated `game`
* `created_date`: represents the time stamp when this record started being valid
* `deprecated_date`: represents the time stamp when this record stops being valid

If the `deprecated_date` of a `game_version` record is not set, the associated `game` is currently active.
Therefore, only one `game_version` per `game_history` may have an unset `deprecated_date` field.
Additionally, the period of validity of `game_version`s of the same `game_history` may not overlap.

When a new `game` record is created, its associated `game_version` references a `game_history`.
Multiple `game_version` records can reference the same `game_history`.
This means, those `game` records belong to the same game i.e. are mutations of the game's data.
The `game_history` only has an `id` field to identify it in the database.

:::mermaid
erDiagram

game_history {
    id int PK "not null"
}

game_version {
    id int PK "not null"
    history_id int FK "not null"
    created_date timestamptz "not null default clock_timestamp()"
    deprecated_date timestamptz
}

game {
    id int PK "not null"
    version_id int FK "not null"
    name varchar "not null"
}

game_history ||--|{ game_version : contains-versions
game_version ||--|| game : represents-mutations-of
:::
