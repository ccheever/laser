use exact_data_seam::Value;
fn main() {
    let mut seed = 42u32;
    for at in [1000., 1800000., 1200000., 3000000.] {
        let board = Value::list(
            vec![1000., at]
                .into_iter()
                .map(|t| {
                    Value::record(vec![
                        Value::Unit,
                        Value::Unit,
                        Value::Unit,
                        Value::Unit,
                        Value::Number(t),
                    ])
                })
                .collect(),
        );
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        for now in [600000., 1800000., at, at + 1., (seed % 1800000) as f64] {
            let result = caltrain_data::map::train_progress(&board, now).unwrap_or(-1.);
            println!("ct_progress(at: {at:?}, now: {now:?})=={result:?}");
        }
    }
}
