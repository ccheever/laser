include!("abi/symbols.rs");
fn constant(which: u32) -> String {
    let n = -at_ledger_constants(which, &mut []).unwrap();
    let mut bytes = vec![0; usize::try_from(n).unwrap()];
    assert_eq!(at_ledger_constants(which, &mut bytes).unwrap(), n);
    String::from_utf8(bytes).unwrap()
}
fn main() {
    println!("pub const UNOWNED:&str={:?};", constant(0));
    println!("pub const BUILD_PATHS:&str={:?};", constant(1));
    let mut groups: Vec<(&str, Vec<&str>)> = vec![];
    let text = constant(2);
    for row in text.lines() {
        let (group, key) = row.split_once(' ').unwrap();
        if groups.last().map(|p| p.0) != Some(group) {
            groups.push((group, vec![]));
        }
        groups.last_mut().unwrap().1.push(key);
    }
    println!("pub const FORBIDDEN:&[(&str,&[&str])]=&[");
    for (group, keys) in groups {
        println!("({group:?},&{keys:?}),");
    }
    println!("];");
    let sent = constant(3);
    let pairs: Vec<_> = sent.lines().map(|s| s.split_once(' ').unwrap()).collect();
    println!("pub const SENTINELS:&[(&str,&str)]=&{pairs:?};");
}
