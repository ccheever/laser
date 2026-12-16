// Exact public text, including punctuation and quoting. The executable
// reference for the walkers is additionally exercised in generated.rs.
fn messages(rows: &mut Vec<Value>) {
    let a = "a\0\t\r\n\u{1}\\\"\u{7f}\u{80}\u{301}\u{200b}💾\u{10ffff}";
    let b = "elsewhere";
    let c = "here";
    let mut sample =
        |kind: u32, n: u64, text: String| rows.push(json!(["message", kind, n, a, b, c, text]));
    let n = u64::MAX;
    sample(0, n, format!("node {n}"));
    sample(1, 200, format!("response {}", 200));
    sample(2, 0, "called".into());
    sample(3, 0, "reply absent".into());
    use exact_engine_api::FailureKind::*;
    for e in [Network, Timeout, Refused, Status, Decode] {
        sample(4 + e as u32, 0, format!("failed {e:?} {a:?}"));
    }
    use exact_engine_api::CallFailureKind::*;
    for e in [UnknownSource, BadArguments, Unavailable] {
        sample(9 + e as u32, 0, format!("failed {e:?} {a:?}"));
    }
    for x in [
        0.,
        -0.,
        1.25,
        -12.5,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        f64::MAX,
    ] {
        sample(12, x.to_bits(), x.to_string());
    }
    sample(13, n, format!("{a} at turn {n}"));
    sample(14, n, format!("abandoned generation {n}"));
    sample(15, n, format!("{a}/{n}@0"));
    sample(16,0,format!("request {a} is session {b}'s, not this session's ({c}); ask `why` in that session's app"));
    sample(
        17,
        0,
        format!("abandoned provenance spill for request {a} is unreadable"),
    );
    sample(
        18,
        n,
        format!("no request {n} was issued in this session's record; {ANSWERS}"),
    );
    sample(19, n, format!("no node {n} is in the scene now; {ANSWERS}"));
    sample(
        20,
        0,
        format!("`{a}` is no request, state path or test id of this session; {ANSWERS}"),
    );
    sample(21, 0, "a refused turn".into());
    sample(22, n, format!("superseded by request {n}"));
    sample(23, 0, format!("left the route {a} for {b}"));
    sample(24, 0, "its owner went".into());
    sample(25, 0, Commit::Accepted.to_string());
    sample(26, 0, Commit::Refused { cause: a.into() }.to_string());
    sample(27, 0, Commit::ReplyRefused { cause: a.into() }.to_string());
    for (i, name) in ["observed", "shown", "native", "submit"].iter().enumerate() {
        sample(28 + i as u32, 0, name.to_string());
    }
    for &v in Verdict::ALL {
        sample(32 + v as u32, 0, format!("{v:?}"));
    }
    for (i, v) in [
        Verdict::CommitRefused,
        Verdict::AppRefused,
        Verdict::ReplyRefused,
    ]
    .iter()
    .enumerate()
    {
        sample(54 + i as u32, 0, v.fix().into());
    }
    sample(57, 0, "restore".into());
    sample(58, 0, "release without a recorded turn".into());
    sample(59, 0, format!("{a:?}"));
    sample(60, 0, format!("no node has test ID {a:?}"));
    sample(61, 0, format!("could not resolve test ID {a:?}"));
    sample(62, 0, "open the app before reading layout".into());
    sample(63, 0, format!("{a:?} has no layout box"));
    sample(64, 0, format!("{a:?} is covered by another route"));
    sample(65, 0, format!("{a:?} has no reported text baseline"));
    sample(66, 0, format!("unknown layout measurement {a:?}"));
    sample(
        67,
        0,
        format!("the door refused the test failure: Verdict({a})"),
    );
}
