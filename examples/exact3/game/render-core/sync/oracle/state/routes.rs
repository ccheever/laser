include!("bindings/routes.rs");
use exact_game_core::data::KeyMap;

fn main() {
    let n: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut map = host::Session::new(1).unwrap();
    let mut reference = KeyMap::<u64, u32>::new();
    let mut seed = 0x3a91f00du64;
    let (mut queries, mut edits) = (0, 0);
    for i in 0..n {
        if i % 128 == 0 {
            if i != 0 {
                map.destroy(0).unwrap();
            }
            map.create(0).unwrap();
            reference = KeyMap::new();
        }
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let id = match i % 8 {
            0 => 0,
            1 => u64::MAX,
            2 => 1 << 32,
            3 => seed % 8,
            _ => seed,
        };
        let mut row = [0; 2];
        let pos = map.window(0, id, &mut row).unwrap();
        let found = (pos >> 32 == 1 && row[0] == id).then_some(row[1] as u32);
        let previous = reference.get(id).copied();
        assert_eq!(found, previous, "step {i}, look {id}");
        queries += 1;
        let accepted = map.insert(0, pos as u32, id, i).unwrap();
        assert_eq!(accepted, previous.is_none(), "step {i}, look {id}");
        if previous.is_none() {
            reference.set(id, i);
        }
        edits += 1;
        let p = map.window(0, id, &mut row).unwrap();
        assert_eq!(p >> 32, 1, "step {i}, look {id}");
        assert_eq!(
            row,
            [id, u64::from(*reference.get(id).unwrap())],
            "step {i}"
        );
        queries += 1;
    }
    println!("{{\"queries\":{queries},\"edits\":{edits}}}");
}
