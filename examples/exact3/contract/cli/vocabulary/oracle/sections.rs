// Appended to a scratch copy so the unmodified private helpers are visible.
pub(super) fn projected() -> Vec<String> {
    let map = overrides();
    let mut overrides = String::new();
    for (key, _) in section("functions")
        .lines()
        .filter_map(|l| l.split_once(": "))
    {
        overrides += &format!("{key}\0{}\0", map[key]);
    }
    let (lines, intrinsics) = function_lines();
    let lines = format!("  {}\n  {intrinsics}\n\n", lines.join("\n  "));
    let tags = tag_lines()
        .into_iter()
        .map(|t| {
            format!(
                "{}\0{}\0{}\0",
                t.tags.join(" "),
                t.attrs.join(" "),
                t.events.join(" ")
            )
        })
        .collect();
    let steps = format!("  {}\n", steps().join("\n  "));
    let parts = part_calls()
        .into_iter()
        .map(|(k, v)| format!("{k}\0{v}\0"))
        .collect();
    let hows = hows()
        .into_iter()
        .map(|h| format!("{}\0{}\0{}\0{}\0", h.title, h.rule, h.kind, h.code))
        .collect();
    vec![
        section("rules").into(),
        overrides,
        lines,
        tags,
        steps,
        operations(),
        parts,
        hows,
    ]
}
