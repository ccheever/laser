// Test-only conversions to standalone K loans. The expected bytes
// always come from the separate reference binary, never this crate.
pub fn fixture(src:&str,other:&str)->Vec<u8>{
    let mut w=Input::default();
    let a=crate::parse(src).unwrap().write(&mut w);
    let b=crate::parse(other).unwrap().write(&mut w);
    let d=w.document();
    let events=crate::parser::parse_cst_events(src).1.into_iter().flat_map(|e|[e.start_raw,e.end_raw,e.kind as u32,e.seq]).collect::<Vec<_>>();
    let mut data=vec![];
    for n in [a as usize,b as usize,d.rows.len(),d.cells.len(),d.ranges.len(),d.edges.len(),d.bytes.len(),events.len()]{
        data.extend(u32::try_from(n).unwrap().to_le_bytes());
    }
    for x in d.rows{data.extend(x.to_le_bytes())}
    for x in d.cells{data.extend(x.to_le_bytes())}
    for x in d.ranges.into_iter().chain(d.edges).chain(events){data.extend(x.to_le_bytes())}
    data.extend(d.bytes);
    data
}
