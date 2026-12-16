fn verify(name:&'static str, discard:bool)->Result<(),&'static str> {
    ea_k::challenge(name,discard);
    let observed=observe();
    assert_eq!(ea_k::entry_bits(),MASK,"missing native viewport or collection call");
    let expected=include_str!("guard.stock");
    if name.is_empty() {
        assert_eq!(observed,expected);
        return Ok(())
    }
    assert_eq!(ea_k::seen(),if discard {3} else {1},"fault did not run for {name}");
    let field=|s:&str|s.lines().find(|line|line.starts_with(&format!("{name} "))).unwrap().to_owned();
    if discard {assert_eq!(observed,expected,"stock body did not restore {name}")}
    if field(&observed)==field(expected) {Err("ignored K answer")} else {Ok(())}
}

fn main(){
    verify("",false).unwrap();
    eprintln!("native API guard matched {} calls",ea_k::entry_bits().count_ones());
    for name in NAMES {
        verify(name,false).unwrap_or_else(|why|panic!("{name} {why}"));
        assert_eq!(verify(name,true),Err("ignored K answer"));
        eprintln!("native answer changed and stock substitution refused {name}");
    }
}
