use serde::Serialize;

// DTOs should only use easily (de-)serializable types, because they will be used in JS/TS.
//  -> numbers, strings, Option, Vec
//  -> Result and enums should be avoided, as deserializing can be difficult

struct GamesDataRow {
    name: String,
    store: StoreRef,
    developer: DeveloperRef,
    publisher: PublisherRef,
    // Can only be None if price is unknown and can't be looked up.
    price: Option<Price>,
    // Can only be None if the game is not available in this store anymore.
    usual_price: Option<Price>,
    last_store_check_date: Date,
    // Can only be None if the purchase date is unknown and can't be looked up.
    purchase_date: Option<Date>,
    // Can only be None if the game hasn't been played before or play sessions are unknown and can't be looked up.
    last_played_date: Option<Date>,
    // Can only be None if the game in this store has no public rating yet.
    in_store_rating: Option<Rating>,
}

/// Developers are represented as a struct (instead of just name string) for forwards compatibility.
/// Currently, there's no need for extra fields, but that might change in the future.
struct DeveloperRef {
    name: String,
}

/// Publishers are represented as a struct (instead of just name string) for forwards compatibility.
/// Currently, there's no need for extra fields, but that might change in the future.
struct PublisherRef {
    name: String,
}

/// Developers are represented as a reference.
/// The `id` field can be used to look up the store.
struct StoreRef {
    id: i32,
    name: String,
}

/// Represents a game price.
/// The real value can be calculated as `(raw_value as float) * 10^magnitude`.
struct Price {
    raw_value: u32,
    magnitude: i8,
    currency: String,
}

/// Represents a game rating in a store.
/// Depending on the store, the value range is different.
/// A normalized value can be calculated as `(raw_value as float) / max_value`.
struct Rating {
    raw_value: u32,
    max_value: u32,
}

struct Date {
    day: u8,
    month: u8,
    year: u8,
}

/// The page DTO contains a vector of items, the number of items, the page index and total page count.
/// Items must be serializable, because they will be sent over the network and deserialized by a client.
struct Page<T>
where
    T: Serialize,
{
    items: Vec<T>,
    item_count: u32,
    page_index: u32,
    page_count: u32,
}
