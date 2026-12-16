fn has_macos_sdk(developer: &Path) -> bool {
    let mut phase = 0;
    let mut found = false;
    let mut d = [0; 128];
    loop {
        let op = k::xcli_build_sdk(phase, found, &mut d).unwrap();
        if op == 0 || op == 1 {
            return op == 1;
        }
        let len = usize::try_from(op - 2).unwrap();
        found = developer
            .join(std::str::from_utf8(&d[..len]).unwrap())
            .is_dir();
        phase += 1
    }
}
fn publish_web(options: &exact_static_web::Build, toolchain: &str) -> exact_op::Envelope {
    use exact_static_web::{build_record::Recording, build_recorded_with_measure, Measure};
    let recording = Recording {
        toolchain,
        previous: None,
    };
    let measure = match k::xcli_web_measure().unwrap() {
        1 => Measure::RawOnly,
        2 => Measure::ExactBrotli,
        _ => unreachable!(),
    };
    build_recorded_with_measure(options, Some(&recording), measure)
}
