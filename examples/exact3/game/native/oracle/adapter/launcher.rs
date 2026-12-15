fn registered(renderer: &mut exact_game_native::Renderer) {
    for index in 0.. {
        match gn::gn_register(GAME_INDEX, index).unwrap() {
            0 => return,
            // REGISTER
            _ => unreachable!(),
        }
    }
}

fn main() -> std::process::ExitCode {
    let mut plan = [0; 4];
    let mut title = [0; 13];
    let len = gn::gn_fixture(GAME_INDEX, DRIFT_SEED, DIMENSIONS, &mut plan, &mut title).unwrap();
    let mut name = [0; 13];
    let mut start: Option<Start<GAME_TYPE>> = None;
    let mut op = 0;
    let mut reply = 0;
    // HANDLES
    loop {
        op = gn::gn_fixture_next(GAME_INDEX, BAKED, op, reply, &mut name).unwrap();
        match op {
            1 => start = Some(Start::new(IDENTITY, ARGS).seed(plan[0]).producers(registered)),
            // BUNDLE
            5 => {
                static TITLE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
                return RUN(Options {
                    title: TITLE.get_or_init(|| String::from_utf8(title[..len as usize].to_vec()).unwrap()),
                    start: start.take().unwrap(),
                    bindings: Some(BINDINGS),
                    size: [plan[1] as f32, plan[2] as f32],
                });
            }
            _ => unreachable!(),
        }
    }
}
