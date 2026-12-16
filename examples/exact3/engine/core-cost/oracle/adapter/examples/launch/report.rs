use exact_core_cost::k::*;
pub fn launch() {
    let mut arg = String::new();
    let mut measured: Option<(_, exact_engine_cost::Cost)> = None;
    let mut state = [CCLaunch::default()];
    let mut dst = [0; 128];
    loop {
        let (instructions, ns) = measured
            .as_ref()
            .map(|(_, c)| (c.instructions, c.ns))
            .unwrap_or_default();
        // The only distinguished argument is eight bytes long.
        match cc_launch_core(
            &arg.as_bytes()[..arg.len().min(9)],
            true,
            instructions,
            ns,
            &mut state,
            &mut dst,
        )
        .unwrap()
        {
            0 => return,
            1 => arg = std::env::args().nth(1).unwrap_or_default(),
            2 => {
                measured = Some(exact_engine_cost::measured(match state[0].entry {
                    1 => super::hello::open,
                    _ => panic!("unknown launch entry"),
                }))
            }
            3 => println!(
                "{}",
                std::str::from_utf8(&dst[..state[0].bytes as usize]).unwrap()
            ),
            4 => std::mem::forget(measured.take().unwrap().0),
            _ => panic!("launch refused"),
        }
    }
}
