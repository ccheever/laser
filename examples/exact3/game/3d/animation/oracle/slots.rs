use exact_game_core::ViewId;
struct Instance {
    scope: Option<ViewId>,
}
struct Table {
    playing: Vec<usize>,
    deadlines: Vec<(Option<ViewId>, usize)>,
    instances: Vec<Option<Instance>>,
}
include!("active_body.rs");
pub fn run() {
    let ids = [
        None,
        Some(ViewId(u32::MAX)),
        Some(ViewId(0)),
        Some(ViewId(5)),
        Some(ViewId(0)),
        None,
    ];
    let mut table = Table {
        playing: vec![],
        deadlines: vec![],
        instances: ids.iter().map(|&scope| Some(Instance { scope })).collect(),
    };
    let mut bytes = vec![];
    let mut seed = 98123u32;
    for n in 0..192 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let i = if n < 6 {
            5 - n
        } else if n >= 186 {
            n - 186
        } else {
            (seed as usize >> 16) % 6
        };
        let wanted = n < 6 || (n < 186 && (seed & 4) != 0);
        table.active(i, wanted);
        let mut v = [0u64; 19];
        v[0] = i as u64;
        v[1] = ids[i].map_or(0, |id| id.0 as u64 + 1);
        v[2] = wanted as u64;
        v[3] = table.playing.len() as u64;
        v[4] = table.deadlines.len() as u64;
        for (j, &i) in table.playing.iter().enumerate() {
            v[5 + j] = i as u64;
        }
        for (j, &(scope, count)) in table.deadlines.iter().enumerate() {
            v[11 + 2 * j] = scope.map_or(0, |id| id.0 as u64 + 1);
            v[12 + 2 * j] = count as u64;
        }
        for x in v {
            bytes.extend(x.to_le_bytes());
        }
    }
    std::fs::write("active.bin", bytes).unwrap();
}
