pub fn field(s: &str) -> String {
    format!("~{}", esc(s))
}
pub fn fields(xs: &[&str]) -> String {
    strings(xs.iter().map(|s| field(s)))
}
fn strings(i: impl Iterator<Item = String>) -> String {
    i.collect::<Vec<_>>().join(",")
}
pub fn def(name: &str, kind: Kind, required: bool) -> String {
    let (tag, values) = match kind {
        Kind::Text => (0, String::new()),
        Kind::Uint => (1, String::new()),
        Kind::Bool => (2, String::new()),
        Kind::SafeUint => (3, String::new()),
        Kind::SafeInt => (4, String::new()),
        Kind::Enum(v) => (5, v.iter().map(|s| esc(s)).collect::<Vec<_>>().join("+")),
    };
    format!("{}:{tag}:{}:{values}", esc(name), required as u8)
}
pub fn redirects(rules: &[Redirect]) -> String {
    rules
        .iter()
        .map(|r| {
            format!(
                "\n>|{}|{}|{}|{}",
                field(r.from_pattern),
                field(r.to_route),
                strings(
                    r.param_map
                        .iter()
                        .map(|(d, s)| format!("{}:{}", field(d), field(s)))
                ),
                r.status
            )
        })
        .collect()
}
pub fn declared_frame(
    domain: impl Fn(usize) -> String,
    rows: &[Declared],
    params: &[&str],
    queries: &[&str],
    typed: &[DeclaredParam],
    rules: &[Redirect],
    policies: &[WindowPolicy],
) -> String {
    let mut cfg = format!("!|{}|{}", fields(params), fields(queries));
    for (i, r) in rows.iter().enumerate() {
        let parent = r.parent.map(|v| v.to_string()).unwrap_or_default();
        let flag = match (r.notfound, r.tab) {
            (true, true) => "B",
            (true, false) => "N",
            (false, true) => "T",
            (false, false) => "D",
        };
        let defs = strings(typed.iter().filter(|x| x.route_index == i).map(|x| {
            format!(
                "{}:{}{}",
                def(x.name, x.kind, x.required),
                x.identity as u8,
                x.default_value
                    .map(|s| format!(":{}", esc(s)))
                    .unwrap_or_default()
            )
        }));
        let policy = policies.get(i).map(|p| *p as u32).unwrap_or_default();
        cfg.push_str(&format!(
            "\n{}|{}|{defs}|||||{parent}||{}|{flag}|{policy}",
            field(r.name),
            field(r.pattern),
            domain(i)
        ));
    }
    cfg + &redirects(rules)
}
