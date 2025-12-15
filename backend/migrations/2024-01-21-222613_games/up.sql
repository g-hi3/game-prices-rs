create extension btree_gist;

create table game_history
(
    id serial primary key
);

create table game_version
(
    id serial,
    history_id int not null,
    created_date timestamptz not null default clock_timestamp(),
    deprecated_date timestamptz,

    primary key (id),
    foreign key (history_id) references game_history (id),
    check (created_date <= clock_timestamp()),
    check (deprecated_date <= clock_timestamp()),
    check (created_date < deprecated_date),
    exclude using gist (
        history_id with =,
        tstzrange(created_date, deprecated_date, '[]') with &&),
    exclude using gist (history_id with =)
        where (deprecated_date is null)
);

create table game
(
    id serial,
    version_id int not null,
    name varchar not null,

    primary key (id),
    foreign key (version_id) references game_version (id)
);

create view active_game (id, name) as
select game.id, game.name
from game_history
join game_version
    on game_history.id = game_version.history_id
join game
    on game_version.id = game.version_id
where game_version.deprecated_date is null;
