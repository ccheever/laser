// Probe a raw drawing completion before it is consumed by Canvas selection.
fn drawer_roster(bytes: &[u8]) -> Option<Vec<(String, usize)>> {
    if std::env::var("AT_BYPASS").as_deref()==Ok("selection_drawer_roster") {return None;}
    let mut names = vec![0;bytes.len()];
    let mut pairs = vec![0;bytes.len()*3];
    let n=at_bridge::at_selection_drawer_roster(bytes,&mut names,&mut pairs).unwrap();
    if n == -2 {return None;}
    let rows=usize::try_from(n).unwrap();
    Some(pairs[..3*rows].chunks_exact(3).map(|p| {
        let s=std::str::from_utf8(&names[p[0] as usize..p[1] as usize]).unwrap();
        (s.to_owned(),usize::try_from(p[2]).unwrap())
    }).collect())
}
