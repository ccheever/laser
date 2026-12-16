// Negative client. A column must never escape the borrow of its root.
mod columns;
use columns::ColumnRoots;
use exact_game_store::{Column, Store};

pub fn escape(store: &Store) -> &Column {
    let root = ColumnRoots::bind(store, None).unwrap();
    root.probe(2).unwrap()
}
