use laser_cli::session::Protocol;
use laser_core::Json;
use std::{hint::black_box, io::Cursor, time::Instant};

fn median(samples: &mut [f64]) -> f64 {
    samples.sort_by(f64::total_cmp);
    (samples[(samples.len() - 1) / 2] + samples[samples.len() / 2]) / 2.0
}

#[test]
#[ignore = "manual performance measurement; no wall-clock assertion in CI"]
fn warm_check_and_session_evaluation() {
    let base = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/subscription");
    let mut check = Vec::new();
    let mut directory = Vec::new();
    for (args, samples, expected) in [
        (
            vec![
                "check".to_string(),
                format!("{base}/client.lsr"),
                format!("{base}/tests.lsr"),
            ],
            &mut check,
            0,
        ),
        (
            vec!["check".to_string(), base.to_string()],
            &mut directory,
            1,
        ),
    ] {
        for i in 0..23 {
            let start = Instant::now();
            let mut output = Vec::new();
            let code = laser_cli::run(&args, &mut Cursor::new([]), &mut output);
            // The directory walk currently includes independent negative fixtures.
            assert_eq!(code, expected, "{}", String::from_utf8_lossy(&output));
            black_box(output);
            if i >= 3 {
                samples.push(start.elapsed().as_secs_f64() * 1000.0);
            }
        }
    }
    let mut session = Protocol::new();
    let load = session.handle_line(r#"{"op":"load","id":0,"files":[{"path":"budget.lsr","text":"fn answer() -> i53 { 42 }"}]}"#);
    assert_eq!(load.get("ok"), Some(&Json::Bool(true)));
    let request = r#"{"op":"eval","id":1,"expr":"40 + 2"}"#;
    for _ in 0..3 {
        assert_eq!(
            session.handle_line(request).get("value"),
            Some(&42i64.into())
        );
    }
    let mut eval = Vec::new();
    for _ in 0..100 {
        let start = Instant::now();
        let response = session.handle_line(request);
        black_box(response.to_string_compact());
        assert_eq!(response.get("value"), Some(&42i64.into()));
        eval.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    println!(
        "warm check subscription directory (includes negative fixtures, exit 1): {:.3} ms median (20 after 3 warmups; target 1000 ms)",
        median(&mut directory)
    );
    println!(
        "warm check subscription positive sources: {:.3} ms median (20 after 3 warmups; target 1000 ms)",
        median(&mut check)
    );
    println!(
        "warm session 40 + 2 including JSON response: {:.3} ms median (100 after 3 warmups; target 100 ms)",
        median(&mut eval)
    );
}
