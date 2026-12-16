// The old 2^26-word cap split this pair of valid tables. Rust's full
// quadratic check would take days here. Exercise the K adapter directly.
use exact_route::{CheckedTable, Route, Table};

#[test]
fn chain_capacity() {
    let mut t = Table::default();
    for i in 0..218_304usize {
        t.routes.push(Route {
            name: format!("r{i:06}"),
            pattern: if i == 0 { "/".into() } else { format!("/r{i:06}") },
            parent: i.checked_sub(1),
            tab: i == 0,
            notfound: false,
            allowed_values: None,
        });
    }
    let last = t.routes.pop().unwrap();
    t.check().unwrap();
    let before = t.routes.len();
    t.routes.push(last);
    t.check().unwrap();
    let checked = CheckedTable::new(t, false).unwrap();
    let n = checked.routes.len();
    assert_eq!(checked.index_named(&format!("r{:06}",n-1)), Some(n-1));
    println!("chain checked at {before} and {n} rows, published and searched at {n}");
}
