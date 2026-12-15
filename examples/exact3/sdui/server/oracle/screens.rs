fn demo_cases() {
    let hash = demo::demo_envelope_digest();
    for (i, (section, rev, clicks, unknown, matched, seq)) in [
        ("finance", 1, 0, false, false, 2),
        ("study", 5, 7, true, true, 0),
        ("other", 10, 9, false, false, 90),
        ("overview", 1, 0, true, true, 40),
    ]
    .into_iter()
    .enumerate()
    {
        let screen = demo::compile_demo_screen(section, 1, 0, unknown);
        let client = matched.then_some(screen.skeleton_id);
        let stream = demo::build_screen_x3rs_stream(section, rev, clicks, unknown, client, seq);
        test("showcase",i,format!("ss_check_showcase(section: {},hash: {hash},rev: {rev},clicks: {clicks},unknown: {unknown},matched: {matched},seq: {seq},skeleton: {},stream: {})",lit(section),bytes(&screen.skeleton_bytes),bytes(&stream)));
    }
}
