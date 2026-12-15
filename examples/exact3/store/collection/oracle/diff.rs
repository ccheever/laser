mod changes {
    use super::vector;
    use crate::fixture::*;
    use exact_collection_api::ordered::Map;
    use exact_collection_api::*;
    use std::sync::Arc;
    struct Held {
        key: Vec<u8>,
        value: Presented,
    }
    struct View {
        rows: Map<Vec<u8>, Arc<Held>>,
        keys: Map<Vec<u8>, Vec<u8>>,
    }
    /*diff*/
    /*packet*/
    fn view(mut seed: u32, full: bool) -> View {
        let mut rows = Map::new();
        let mut keys = Map::new();
        let collection = SCHEMA.collection(MESSAGES).unwrap();
        for i in 0..(if full { 256 } else { 6 }) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            if !full && seed % 3 == 0 {
                continue;
            }
            let id = format!("k{i}");
            let mut row = message(&id, (seed % 7) as f64);
            row.fields[4] = Value::Text(format!("text {}", seed % 4));
            let position = collection.position(&row).unwrap();
            let identity = Identity {
                collection: MESSAGES,
                key: key(&id),
            };
            let key = collection.key(&identity.key).unwrap();
            let pos = collection.position_key(&position).unwrap();
            keys.insert(key.clone(), pos.clone());
            rows.insert(
                pos,
                Arc::new(Held {
                    key,
                    value: Presented {
                        at: Located { identity, position },
                        row,
                    },
                }),
            );
        }
        View { rows, keys }
    }
    pub fn cases() {
        for i in 0..36 {
            let a = view(i, i == 35);
            let b = view(if i % 5 == 0 { i } else { 91 + i }, i == 35);
            let bytes = packet(&a, &b);
            let mut changes = vec![];
            let index =
                |at: &Located| b.rows.values().position(|r| r.value.at == *at).unwrap() as u32;
            for edit in diff(&a, &b) {
                let words = match edit {
                    Edit::Delete(d) => [1, d.index, 0, d.index],
                    Edit::Insert(d) => [2, 0, d.index, index(&d.row.at)],
                    Edit::Move(d) => [3, d.from, d.to, index(&d.at)],
                    Edit::Update(d) => [4, d.index, 0, index(&d.row.at)],
                };
                for word in words {
                    changes.extend(word.to_be_bytes());
                }
            }
            vector(
                "diff",
                &[
                    &(a.rows.len() as u32).to_be_bytes(),
                    &(b.rows.len() as u32).to_be_bytes(),
                    &(bytes.len() as u32).to_be_bytes(),
                    &bytes,
                    &changes,
                ],
            );
        }
    }
}
pub fn changes() {
    changes::cases()
}
