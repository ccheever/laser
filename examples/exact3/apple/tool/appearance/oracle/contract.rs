const NEEDLES:&[&str]=include!("needles.in");
fn violations_of_source(input:&[u8])->u32 {
    let Ok(text)=std::str::from_utf8(input) else {return 8192};
    let mut broken=0;
    for (i,needle) in NEEDLES.iter().enumerate() {
        if text.contains(needle)==(i==12) { broken |= 1<<i; }
    }
    broken
}
