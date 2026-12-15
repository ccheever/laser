include!("breaks.rs");

fn sample(mode: u8, a: Pose, b: Pose, t: f32, broke: bool) -> Pose {
    let pick: Between = match mode {
        0 => Pose::between,
        1 => Pose::between_unsigned,
        2 => Pose::between_as_given,
        _ => unreachable!(),
    };
    let p = pick(a, b, t, broke);
    print!("b {mode} {} {}", broke as u8, t.to_bits());
    for (i, x) in [a, b, p].into_iter().enumerate() {
        let (v, q, s) = (x.translation, x.rotation, x.scale);
        for n in [v.x, v.y, v.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z] {
            print!(
                " {}",
                if i == 2 && n.is_nan() {
                    0x7fc00000
                } else {
                    n.to_bits()
                }
            );
        }
    }
    println!();
    p
}

fn between_cases() {
    interpolation(|a, b, t, c| sample(0, a, b, t, c)).unwrap();
    admitted(|a, b, t, c| sample(0, a, b, t, c)).unwrap();
    refused(
        interpolation(|a, b, t, c| sample(1, a, b, t, c)),
        "halfway through a turn of 100 degrees given as -q",
    );
    refused(
        admitted(|a, b, t, c| sample(2, a, b, t, c)),
        "with a break true, a rotation of length 2 is drawn",
    );
}
