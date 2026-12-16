// Freeze observable results of the public Rust entry points. Run on
// each workspace and require identical inputs and expected answers.
use exact_core_cost::{
    calibrate, classes, counts, decode,
    drive::{rows_op, Op},
    product::rows,
};

fn main() {
    let v = [
        0.,
        -0.,
        f32::from_bits(1),
        -f32::from_bits(1),
        1.,
        1. / 64.,
        1. / 128.,
        -1. / 128.,
        f32::NEG_INFINITY,
        f32::INFINITY,
        f32::NAN,
    ];
    for x in v {
        for y in v {
            println!(
                "class\t{}\t{}\t{}",
                x.to_bits(),
                y.to_bits(),
                classes::coordinate(x, y) as u32
            );
        }
    }
    calibrate::start_layout_capture();
    println!("capture\t{}", calibrate::stop_layout_capture());
    let plan = decode(rows::BYTES);
    rows_op(rows::core(&plan), 10, Op::Press(2), |e| {
        let notes = counts(e);
        if let Some((scene, layout, demand)) = e.work() {
            for (g, (prefix, debug)) in [
                ("scene.", format!("{scene:?}")),
                ("layout.", format!("{layout:?}")),
                ("demand.", format!("{demand:?}")),
            ]
            .iter()
            .enumerate()
            {
                print!("counts\t{g}\t{debug}");
                for (key, n) in &notes {
                    if key.starts_with(prefix) {
                        print!("\t{key}\t{n}")
                    }
                }
                println!();
            }
        }
    });
}
