mod k {
    include!(env!("XCLI_BINDINGS"));
}
include!("record_writer.rs");

fn main() {
    let mut x = 0x8e53f71a99b36038u64;
    let mut r = record(0);
    let mut nested = 0;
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
        let mut loan = k::XcliReceiptLookup::default();
        assert_eq!(k::xcli_lookup(&mut loan, true, false, 12).unwrap(), 1);
        assert_eq!(k::xcli_lookup(&mut loan, true, false, 16).unwrap(), 2);
        assert_eq!(
            build_data(&loan, exact_session_api::Why::Build(r.clone())),
            expected
        );
        // In addition to the million original records, vary the traversal
        // shape independently of the scalar fields in every sixteenth case.
        if i % 16 == 0 {
            let mut varied = r.clone();
            let publication = varied.publication.as_mut().unwrap();
            let seed = publication.plan_replaced_in_place.clone().unwrap();
            for part in 0..((x >> 8) & 3) {
                publication
                    .selection
                    .insert(format!("λ{part}"), format!("{x}\n"));
            }
            if x & 1024 == 0 {
                publication.plan_replaced_in_place = None;
            }
            if x & 2048 == 0 {
                varied.publication = None;
            }
            varied.steps.clear();
            for j in 0..((x >> 12) & 3) {
                let mut step = r.steps[0].clone();
                step.name = format!("step {j}");
                for k in 0..((x >> (14 + 2 * j)) & 3) {
                    let mut input = seed.clone();
                    input.file = format!("{j}/{k}\nλ");
                    input.range = Some([1, 1, 1, 2]);
                    step.inputs.push(input);
                }
                varied.steps.push(step);
            }
            let expected = serde_json::to_vec(&varied).unwrap();
            assert_eq!(
                build_data(&loan, exact_session_api::Why::Build(varied)),
                expected
            );
            nested += 1;
        }
    }
    println!("1000000 {nested}");
}
