#[path = "table_input.rs"]
mod table_input;
/// Project the ordered syntax rows onto an unchecked router table.
pub fn table(decl: &contract_syntax::RoutesDecl) -> exact_route::Table {
    let p = table_input::projection(decl);
    let mut data = vec![0; decl.rows.len() * 16];
    let result = crate::rt::k::ct_routes_table(&p, b"", b"", b"", b"", &mut data).unwrap();
    assert_eq!(result, data.len() as u64);
    let routes = data
        .chunks_exact(16)
        .map(|entry| {
            let index = u32::from_le_bytes(entry[..4].try_into().unwrap()) as usize;
            let row = &decl.rows[index];
            let parent = u64::from_le_bytes(entry[4..12].try_into().unwrap());
            assert_eq!(entry[15], 0);
            exact_route::Route {
                name: row.name.clone(),
                pattern: row.pattern.clone(),
                parent: (entry[12] != 0).then_some(parent as usize),
                tab: entry[13] != 0,
                notfound: entry[14] != 0,
                allowed_values: None,
            }
        })
        .collect();
    exact_route::Table { routes }
}
fn route_request(t: &exact_route::Table, mode: u32, sites: usize, query: &str) -> (u32, Vec<u8>) {
    let (p, pool) = table_input::loan(t, mode, sites);
    let mut region = vec![0; 512];
    let mut dst = vec![0; 256];
    loop {
        let word = crate::rt::k::ct_routes_check_table(
            &p,
            pool.as_bytes(),
            query.as_bytes(),
            b"",
            b"",
            &mut region,
            &mut dst,
        )
        .unwrap();
        if word == u64::MAX {
            region.resize(region.len() * 2, 0);
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        dst.truncate(word as u32 as usize);
        return ((word >> 32) as u32, dst);
    }
}
pub(super) fn route_matches(t: &exact_route::Table, url: &str) -> bool {
    match route_request(t, 1, 0, url).0 {
        0 => false,
        1 => true,
        _ => unreachable!(),
    }
}
/// Validate a table and attach the selected declaration span.
pub fn check_table(
    decl: &contract_syntax::RoutesDecl,
    t: &exact_route::Table,
) -> Result<(), TypeError> {
    let (code, data) = route_request(t, 0, decl.rows.len(), "");
    let id = match code {
        0 => return Ok(()),
        1 => "route-duplicate",
        2 => "route-shadowed",
        3 => "route-parent-param",
        4 => "route-root",
        5 => "route-pattern",
        _ => unreachable!(),
    };
    let at = u32::from_le_bytes(data[..4].try_into().unwrap());
    let span = if at == u32::MAX {
        decl.span
    } else {
        decl.rows[at as usize].span
    };
    err(id, String::from_utf8(data[4..].to_vec()).unwrap(), span)
}
