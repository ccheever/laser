#[path = "admission.rs"]
mod judge;
use judge::*;
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut i = 0;
    let mut sample = |bar, pair: Option<[f64; 2]>| {
        let (status, limit) = match std::panic::catch_unwind(|| judge_by([bar], [pair])) {
            Ok(v) => match v.as_slice() {
                [] => (0, 0.0),
                [Finding::Miss(_, _, l)] => (1, *l),
                [Finding::Unread(_)] => (2, 0.0),
                _ => unreachable!(),
            },
            Err(_) => (3, 0.0),
        };
        let [n, c] = pair.unwrap_or_default();
        println!("pub fn test_threshold_{i}() -> bool:");
        println!(
            "\tlet pair=GmPair(present: {}, native: f64_from_bits({}), control: f64_from_bits({}))",
            pair.is_some() as u32,
            n.to_bits(),
            c.to_bits()
        );
        println!(
            "\tlet found=gm_judge(pair:, share: f64_from_bits({}))",
            bar.1.to_bits()
        );
        println!(
            "\treturn found.status=={status} and f64_to_bits(found.limit)=={}",
            limit.to_bits()
        );
        i += 1;
    };
    for (bar, control) in BARS
        .into_iter()
        .zip([100., 100., 100., 100., 50.])
        .chain(VULKAN_BARS.into_iter().zip([100.; 3]))
    {
        let limit = control * bar.1;
        for n in [limit, limit + 1., limit.next_up(), limit.next_down()] {
            sample(bar, Some([n, control]));
        }
        sample(bar, None);
    }
    for bad in [0., -1., f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        sample(BARS[0], Some([bad, 1.]));
        sample(BARS[0], Some([1., bad]));
    }
    let mut seed = 91u64;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        sample(
            BARS[(seed % 5) as usize],
            Some([(seed >> 32) as f64, seed as u32 as f64]),
        );
    }
}
