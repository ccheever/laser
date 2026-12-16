pub fn bundle(root: &Path) -> Option<String> {
    stamped_bundle_id(root)
}
pub fn ambiguous(items: &[HumanSimulator]) -> String {
    format_ambiguous(items)
}
pub fn pick(
    items: &[HumanSimulator],
    last: Option<&str>,
    text: &str,
) -> (Result<Option<HumanSimulator>, String>, Vec<u8>) {
    INPUT.with(|v| *v.borrow_mut() = text.to_owned());
    let r = pick_simulator_interactive(items, last, &mut Some(TerminalGuard));
    (r, OUTPUT.with(|s| std::mem::take(&mut *s.borrow_mut())))
}
