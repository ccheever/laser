// The same inputs are replayed by the portable suite and the public adapter.
use exact_game_core::{Entity, Owner};
use exact_game_fx::{Emit, Id, Tick};

pub fn cases() -> Vec<u8> {
    let mut bytes = vec![];
    let owners = [
        Owner::Entity(Entity {
            index: 0,
            generation: 0,
        }),
        Owner::Entity(Entity {
            index: u32::MAX,
            generation: 7,
        }),
        Owner::Instance {
            scope: (1, 2),
            key: vec![0].into(),
        },
        Owner::Instance {
            scope: (7, u32::MAX),
            key: vec![0, 0xff, 1, 0].into(),
        },
    ];
    for id in [0, 1, 2, 3, 7, 1 << 31, u32::MAX] {
        for since in [0, 1, 2, 3, (1 << 32) - 1, (1 << 32) + 1, u64::MAX] {
            for seed in [None, Some(0), Some(u32::MAX)] {
                let mut g = Emit::stream(Id(id)).since(Tick(since)).now;
                g.seed = seed;
                for owner in &owners {
                    let (a, b, key): (_, _, &[u8]) = match owner {
                        Owner::Entity(e) => (e.index, e.generation, &[]),
                        Owner::Instance { scope, key } => (scope.0, scope.1, key),
                    };
                    let mut padded = [0; 4];
                    padded[..key.len()].copy_from_slice(key);
                    for word in [
                        id,
                        since as u32,
                        (since >> 32) as u32,
                        u32::from(seed.is_some()),
                        seed.unwrap_or(0),
                        a,
                        b,
                        g.seed_word(owner),
                        key.len() as u32,
                    ] {
                        bytes.extend(word.to_le_bytes());
                    }
                    bytes.extend(padded);
                }
            }
        }
    }
    bytes
}
