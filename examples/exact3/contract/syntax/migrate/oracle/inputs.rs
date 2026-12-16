fn main(){
    for row in include_str!("calls").lines() {
        let h=row.split('\t').nth(1).unwrap();
        let s=(0..h.len()).step_by(2).map(|i|u8::from_str_radix(&h[i..i+2],16).unwrap()).collect::<Vec<_>>();
        observed::migrate::observe(std::str::from_utf8(&s).unwrap());
    }
}
