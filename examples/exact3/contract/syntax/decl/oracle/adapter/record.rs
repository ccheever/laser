fn record(d: &Rows, op: u32, replies: &[u32], dst: &[u8], status: u32, value: u32) {
    use std::io::Write;
    let Some(name) = std::env::var_os("CS_DECL_TRACE") else {
        return;
    };
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(name)
        .unwrap();
    let mut data = vec![];
    let words = d.a[0] as usize;
    let n = d.a[3] as usize;
    for w in [
        op,
        status,
        value,
        u32::try_from(d.tokens.len() - d.first).expect("checked ABI length"),
        u32::try_from(d.text.len()).expect("checked ABI length"),
        u32::try_from(replies.len()).expect("checked ABI length"),
        u32::try_from(words).expect("checked ABI length"),
        u32::try_from(n).expect("checked ABI length"),
    ]
    .iter()
    .chain(d.tokens[d.first..].iter())
    .chain(replies.iter())
    .chain(d.a[..words].iter())
    {
        data.extend(w.to_le_bytes());
    }
    data.extend(d.text.as_bytes());
    data.extend(&dst[..n]);
    file.write_all(&data).unwrap();
}

// Differential instrumentation only. Count completed ABI calls independently
// of the projected answer, so returning the Rust answer cannot pass.
thread_local! {
    static VISITS: std::cell::RefCell<[u64;305]> = const { std::cell::RefCell::new([0;305]) };
    static WORK: std::cell::Cell<(u64,u64,u64)> = const { std::cell::Cell::new((0,0,0)) };
}
fn packed(n: usize) {
    WORK.with(|c| {
        let (tokens, steps, calls) = c.get();
        c.set((tokens + n as u64, steps, calls))
    });
}
fn visited(op: u32, start: u32, end: u32) {
    VISITS.with(|v| v.borrow_mut()[op as usize] += 1);
    WORK.with(|c| {
        let (tokens, steps, calls) = c.get();
        c.set((tokens, steps + u64::from(end.saturating_sub(start)), calls + 1))
    });
}
pub(super) fn work() -> (u64, u64, u64) {
    WORK.with(|c| c.replace((0, 0, 0)))
}
pub(super) fn visits(entry: &str) -> u64 {
    let op = match entry {
        "source_decl" => 25,
        "type_expr" => 38,
        "component" => 39,
        "resource" => 42,
        "mutation" => 46,
        "action_body" => 49,
        "task" => 52,
        "collection" => 68,
        "collection_write" => 70,
        "property_decl" => 71,
        "requires_clause" => 75,
        "routes_decl" => 105,
        "members_block" => 139,
        "params_section" => 142,
        "sequence" => 156,
        "tool" => 165,
        "at_write" => 300,
        "implicit_collection_key" => 301,
        "view_write_error" => 302,
        "clause_ahead" => 304,
        _ => panic!("missing operation for {entry}"),
    };
    VISITS.with(|v| v.borrow()[op])
}
