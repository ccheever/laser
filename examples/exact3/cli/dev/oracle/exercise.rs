pub fn cleanup(name: &str) -> Vec<String> {
    with(|j| *j = Job::default());
    MacosRunner::prune_generation_bundle(Path::new("cache"), Path::new(name));
    with(|j| std::mem::take(&mut j.trace))
}
pub fn run(plan: &[(u32, u32)]) -> Vec<String> {
    with(|j| *j = Job::default());
    {
        let mut ios = IosRunner::new("test".into());
        let mut mac = MacosRunner::new("test".into());
        let mut inputs = InputWatch;
        for &(op, f) in plan {
            with(|j| j.fault = f);
            let r = match op {
                0 => ios.launch(Some("iPhone"), false, &mut Some(TerminalGuard)),
                1 => ios.reload(),
                2 => ios.toggle_logs(),
                3 => {
                    ios.stop_logs();
                    Ok(())
                }
                4 => mac.launch(&mut inputs),
                5 => mac.reload(&mut inputs),
                6 => {
                    mac.stop();
                    Ok(())
                }
                7 => ios.launch(None, true, &mut Some(TerminalGuard)),
                _ => unreachable!(),
            };
            record(format!(
                "{r:?} {:?} {} {} {}",
                ios.active_sim.as_ref().map(|d| &d.udid),
                ios.is_active(),
                mac.is_active(),
                mac.rebuilds()
            ))
        }
    }
    with(|j| std::mem::take(&mut j.trace))
}
