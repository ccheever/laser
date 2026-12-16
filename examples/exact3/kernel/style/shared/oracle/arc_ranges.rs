use exact_kernel_style::timeline::{AnimationRange, RangeName};
use std::cell::Cell;
fn main() {
    exact_kernel_style::timeline::link();
    let whole = [-14.75, 65.125];
    for (i, css) in [
        "normal",
        "90% 10%",
        "cover",
        "contain 25% contain 80%",
        "exit 4px entry 1px",
        "normal entry-crossing 15%",
        "exit-crossing -5px normal",
        "-8px contain",
        "entry 10% exit",
        "cover 0px exit-crossing 125%",
    ]
    .into_iter()
    .enumerate()
    {
        let v = AnimationRange::parse(css).unwrap();
        for flags in 0..4u32 {
            let names = Cell::new(0u32);
            let count = Cell::new(0);
            let out = v.place(whole, |name: RangeName| {
                let j = count.get();
                names.set(names.get() | ((name as u32 + 1) << (4 * j)));
                count.set(j + 1);
                if flags & (1 << j) == 0 {
                    return None;
                }
                let x = j as f64;
                Some(name.offsets(31.75 + 50.0 * x, 42.0 - 20.0 * x, 30.25, [2.5, 4.0]))
            });
            print!("{i:02x}{flags:02x}{:02x}{:02x}", names.get(), css.len());
            for b in css
                .bytes()
                .chain(out.into_iter().flat_map(f64::to_le_bytes))
            {
                print!("{b:02x}")
            }
            println!();
        }
    }
}
