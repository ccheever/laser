// Recompile the original update statements with independent rustc flags.
struct DemoState {
    revision: u32,
    server_clicks: u32,
    include_unknown: bool,
}
include!(env!("ACTION_SOURCE"));

fn main() {
    let checked = std::env::args().nth(1).unwrap() == "yes";
    std::panic::set_hook(Box::new(|_| {}));
    let max = u32::MAX;
    for (i, (name, rev, clicks)) in [
        ("bump_counter", max, 1),
        ("bump_counter", 1, max),
        ("bump_counter", max - 1, max - 1),
        ("toggle_unknown", max, max),
        ("toggle_unknown", max - 1, max),
        ("refresh_feed", max, max),
    ]
    .into_iter()
    .enumerate()
    {
        let mut st = DemoState {
            revision: rev,
            server_clicks: clicks,
            include_unknown: false,
        };
        let update =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| action(&mut st, name)));
        let code = update.map_or(3, |v| 1 + v as u32);
        let j = i + 6 * usize::from(checked);
        println!("pub fn test_ss_overflow_{j}() -> bool:\n\treturn ss_check_action_mode(name: b\"{name}\",checked: {checked},rev: {rev},clicks: {clicks},flag: 0,r: {},c: {},f: {},rotate: {code})",st.revision,st.server_clicks,st.include_unknown as u32);
    }
}
