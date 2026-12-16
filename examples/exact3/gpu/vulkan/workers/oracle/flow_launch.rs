fn probe(entry: &str) -> String {
    use vk::Handle as _;
    let cx = context(false);
    match entry {
        "gv_warming_words" => format!("{:?}", warm::reference_words(false)),
        "gv_warming_job" => warm::Kit::new(&cx)
            .unwrap()
            .job()
            .layout
            .as_raw()
            .to_string(),
        "gv_launch_step" => result(warm::Launch::<()>::open(&cx)).to_string(),
        "schedule" | "dispatch" => {
            let kit = warm::Kit::new(&cx).unwrap();
            let compiler = cx.compiler();
            let one = kit.task(&compiler);
            let two = kit.task(&compiler);
            drop(one);
            take();
            two();
            format!("{:?}", take())
        }
        "gv_launch_register" => {
            let mut launch = warm::Launch::<()>::open(&cx).unwrap();
            take();
            launch.registered(&cx, [15, 1], true);
            format!("{:?}", take())
        }
        _ => unreachable!(),
    }
}
