#[path = "admission.rs"]
mod admission;
use admission::Work;
fn main() {
    let mut cases = vec![
        (0, 0),
        (1, 0),
        (0, 1),
        (85, 100),
        (86, 100),
        (u128::MAX, u128::MAX),
        (u128::MAX / 100, u128::MAX / 85),
        (1 << 127, 1),
        ((1 << 65) - 1, 1 << 65),
        ((1 << 119) + (1 << 66) + 1, 1 << 73),
    ];
    let mut seed = 17_u128;
    for i in 0..32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        cases.push((seed >> (i % 11), seed.rotate_left(41) >> (i % 13)));
    }
    for (i, (x, y)) in cases.into_iter().enumerate() {
        let w = Work::Counted {
            cycles: [x, y],
            core: 42,
        };
        let (a, b, c, e) = (x as u64, x >> 64, y as u64, y >> 64);
        let s = w.said("p", "f");
        let m = w.met().unwrap() as u32;
        let checked = if x > u128::MAX / 100 || y > u128::MAX / 85 {
            2
        } else {
            m
        };
        println!("pub fn test_wide_{i}() -> bool:");
        println!("\tvar d: FixedArray[u8, 256]=fixed_new()");
        for (v, expected) in [x, y].into_iter().zip(w.medians().unwrap()) {
            let (lo, hi) = (v as u64, v >> 64);
            let n = expected.len();
            println!("\tif gm_wide_half(lo: {lo}, hi: {hi}, edit d: d.as_mut_slice().take_mut({}))!=GM_SHORT: return false", n - 1);
            println!("\tif gm_wide_half(lo: {lo}, hi: {hi}, edit d: d.as_mut_slice().take_mut({n}))!={n} or not d.as_slice().eq_at(0,b{expected:?}): return false");
        }
        let args = format!("a: {a}, b: {b}, c: {c}, e: {e}");
        println!("\tif gm_wide_met({args}, checked: true)!={checked}: return false");
        println!("\tif gm_wide_met({args}, checked: false)!={m}: return false");
        if x != 0 || y != 0 {
            println!(
                "\tif f64_to_bits(gm_wide_ratio({args}))!={}: return false",
                w.ratio().unwrap().to_bits()
            );
        }
        println!(
            "\tlet n=gm_wide_said({args}, core: 42, counted: true, checked: false, of: b\"p\", frame: b\"f\", reason: b\"\", edit d: d.as_mut_slice())"
        );
        println!("\treturn n=={} and d.as_slice().eq_at(0,b{s:?})", s.len());
    }
}
