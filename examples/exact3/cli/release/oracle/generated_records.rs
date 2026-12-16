mod k {
    include!(env!("XCLI_BINDINGS"));
}
include!("record_writer.rs");

fn main() {
    let mut x = 0x8e53f71a99b36038u64;
    let mut r = record(0);
    for i in 0..1_000_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        r.key = format!("λ\n{x}");
        r.previous_key = (x & 1 != 0).then(|| format!("🦀{i}"));
        let pub_info = r.publication.as_mut().unwrap();
        pub_info.live_plan_revision = (x & 2 != 0).then_some(x);
        pub_info.open_reused = (x & 4 != 0).then_some(x & 8 != 0);
        pub_info.reinstalled = x & 16 != 0;
        pub_info.bundle_bytes = x;
        r.steps[0].elapsed_ms = (x & 32 != 0).then_some(x);
        r.steps[0].reason = (x & 64 != 0).then(|| "λ\t\"".repeat((x % 11) as usize));
        let expected = serde_json::to_vec(&r).unwrap();
        assert_eq!(build_data(exact_session_api::Why::Build(r.clone())), expected);
    }
    println!("1000000");
}
