// Probe a raw drawing completion before it is consumed by Canvas selection.
fn drawer_roster(bytes: &[u8]) -> Option<Vec<(String, usize)>> {
    if std::env::var("AT_BYPASS").as_deref()==Ok("selection_drawer_roster") {return None;}
    let mut names = vec![0;bytes.len()];
    let mut pairs = vec![0;at_views::roster_words(bytes.len())];
    let n=at_bridge::at_selection_drawer_roster(bytes,&mut names,&mut pairs).unwrap();
    if n == -2 {return None;}
    let rows=usize::try_from(n).unwrap();
    Some(pairs[..3*rows].chunks_exact(3).map(|p| {
        let s=std::str::from_utf8(&names[p[0] as usize..p[1] as usize]).unwrap();
        (s.to_owned(),usize::try_from(p[2]).unwrap())
    }).collect())
}

fn drawer_error(bytes:&[u8])->Option<String> {
    if std::env::var("AT_BYPASS").as_deref()==Ok("selection_drawer_error") {return None;}
    let mut scratch=vec![0;bytes.len()];
    let mut dst=vec![0;128];
    loop {
        let n=at_bridge::at_selection_drawer_error(bytes,b"",&mut scratch,&mut dst).unwrap();
        if n<0 {dst.resize(at_views::larger(dst.len()),0);continue}
        if n==0 {return None}
        dst.truncate(n as usize);
        return Some(String::from_utf8(dst).unwrap())
    }
}
