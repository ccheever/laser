#[allow(dead_code)]
mod native;
mod markers;
use exact_store_api::{Batch, Durability, Operation, Store, StoreDirectory};
use exact_store_sqlite::SqliteDirectory;
use rusqlite::Connection;

fn main() {
    native::vectors();
    native::maintenance();
    markers::vectors();
    let dir = tempfile::tempdir().unwrap();
    let mut store = SqliteDirectory.open(dir.path(), 1).unwrap();
    let db = Connection::open(dir.path().join("store.sqlite")).unwrap();
    let mut state = 23u32;
    for n in 0..48 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let (key, value) = match n {
            0..=3 => (24, [974, 975, 16_384, 974][n]),
            4..=7 => (58, [939, 940, 16_384, 939][n - 4]),
            8..=9 => (1024, n - 8),
            _ => (1 + state as usize % 1024, (state >> 16) as usize % 1500),
        };
        let k = vec![5; key];
        let batch = Batch::new([Operation::Put(k.clone(), vec![17; value])]).unwrap();
        store.commit(&batch, Durability::Strict).unwrap();
        let inline: bool = db
            .query_row("SELECT typeof(v)='blob' FROM kv WHERE k=?1", [k], |r| {
                r.get(0)
            })
            .unwrap();
        println!("cell {key} {value} 1002 {inline}");
    }
}
