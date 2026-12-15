mod audit;
mod child_trace;
mod lane_trace;
mod state;
use exact_layout::*;
mod wire;
use wire::*;

fn main() {
    let mut inputs = std::fs::read_to_string("inputs")
        .unwrap()
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|x| x.parse::<u64>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut seed = 0x5d1a70u64;
    for i in 0..256 {
        let mut a = [0u64; 44];
        for x in &mut a {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *x = seed >> 32;
        }
        for j in [
            4, 6, 7, 9, 10, 12, 14, 15, 16, 17, 18, 19, 22, 25, 27, 29, 32, 36, 37, 38, 39, 40, 41,
            42,
        ] {
            a[j] &= 1;
        }
        a[0] %= 3;
        a[2] %= 3;
        a[35] %= 5;
        a[43] = i % 4;
        a[34] = seed;
        if i < 32 {
            a[0] = 0;
            a[1] = 0x80000000;
            a[2] = 0;
            a[3] = 0x7fffffff;
            a[35] = 0;
            a[10] = 1;
            a[12] = 1;
            a[29] = 0;
            a[27] = 0;
            a[14] = 0;
            a[4] = (i >> 2) & 1;
            a[37] = (i >> 3) & 1;
            a[39] = 0;
        }
        inputs.push(a.to_vec());
    }
    let mut bytes = vec![];
    std::fs::write("audit", audit::edges()).unwrap();
    state::intern();
    child_trace::children();
    child_trace::drain();
    lane_trace::lanes();
    let mut hashes = vec![];
    for a in inputs {
        let v = unpack(&a);
        let deps = SubtreeDeps {
            percentage: [a[37], a[38]],
            calc: [a[39], a[40]],
            available_block: a[41],
            clearance: a[42],
            ..Default::default()
        };
        let hints = SubtreeHints {
            node_flags: a[43] as u8,
            ..SubtreeHints::UNPROVEN
        };
        let answer = v.normalize_for(&deps, hints);
        hashes.extend(state::hash(&answer).to_le_bytes());
        for x in encode(&v, &deps, hints)
            .into_iter()
            .chain(encode(&answer, &deps, hints).into_iter().take(37))
        {
            bytes.extend(x.to_le_bytes());
        }
    }
    std::fs::write("cases", bytes).unwrap();
    std::fs::write("hashes", hashes).unwrap();
}
