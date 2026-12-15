// Extra integration probe, run separately from the unmodified suites.
use exact_route::{CheckedTable, Route, Table};

#[test]
fn chain_capacity() {
    let mut t = Table::default();
    for i in 0..218_304usize {
        t.routes.push(Route {
            name: format!("r{i:06}"),
            pattern: if i == 0 {
                "/".into()
            } else {
                format!("/r{i:06}")
            },
            parent: i.checked_sub(1),
            tab: i == 0,
            notfound: false,
            allowed_values: None,
        });
    }
    let last = t.routes.pop().unwrap();
    t.check().unwrap();
    t.routes.push(last);
    let e = t.check().unwrap_err();
    assert_eq!(e.code, "route-capacity");
    assert_eq!(e.message, "route workspace exhausted");
    assert_eq!(e.route, 0);
    assert_eq!(CheckedTable::new(t, true).err(), Some(e));
    println!("chain check passed at 218303 rows and refused at 218304 rows");
}
