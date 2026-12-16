fn probe(entry: &str) -> String {
    let cx = Context::new();
    cx.trace.borrow_mut().no_cache = entry == "batch";
    let c = cx.compiler();
    match entry {
        "injection" => format!("{:?}", cx.deal_pipeline().fault),
        "current" | "signal" | "turn" => {
            drop(c.turn(pipelines::Turn::First));
            c.first_returned().to_string()
        }
        "meet" | "waiting" | "wait_ms" => {
            cx.meet_pipeline_calls(2, std::time::Duration::from_millis(5));
            format!("{:?}", c.hold())
        }
        "deal" | "observe" | "lost" => {
            cx.deal_warming(1, vk::Result::ERROR_DEVICE_LOST);
            drop(c.warm(Default::default()));
            cx.warming_lost().to_string()
        }
        "claim" => c
            .create(Default::default())
            .unwrap()
            .take_for_test()
            .to_string(),
        "finish" | "reply" => {
            SCRIPT.set((-1, 0));
            c.create(Default::default())
                .err()
                .unwrap()
                .as_raw()
                .to_string()
        }
        "batch" | "flags" | "gv_pipeline_step" => {
            drop(c.create(Default::default()).unwrap());
            format!("{:?}", LOG.take())
        }
        "read" | "count" | "begin" | "millis" => {
            SCRIPT.set((-1, 0));
            drop(c.create(Default::default()));
            let calls = cx.pipeline_calls();
            let elapsed = calls.iter().map(|r| r.nanos).sum::<u64>() as f64 / 1e6;
            format!(
                "{:?} {}",
                calls.iter().map(|r| r.warm).collect::<Vec<_>>(),
                cx.pipeline_call_ms().to_bits() == elapsed.to_bits()
            )
        }
        _ => unreachable!(),
    }
}
