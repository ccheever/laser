fn main() {
    let mut seed=0xa222u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>8};
    let flags=["--held","--window","--hash","--seconds","--scale","--size","--ticks","--input","--offscreen","--report","--reload-stdio","--capture-at","--seed","--frames","--screenshot","--load","--save","--wrong"];
    let args=["0","1","2.0","1x2","1e309","-0","-1","NAN","K","0,1","2,1","", "1e-45","--held","1,2,3","0.5x1.75","1e-320","LoadStartsOver","1e-7","0.1","1e3","-.","1E+19"];
    for i in 0..1_000_000{
        let mut words=vec![];
        if i%2==0{words.push("--held".to_owned());}
        for _ in 0..next()%5+1{
            let k=next() as usize%flags.len();
            words.push(flags[k].into());
            if next()%5!=0 && !matches!(k,0|1|2|8|10) {
                let v=match next()%5 {
                    0=>next().to_string(),
                    1=>format!("{}e-{}",next(),next()%400),
                    _=>args[next() as usize%args.len()].to_string(),
                };
                words.push(v);
            }
        }
        let expected=Command::parse(words.clone());
        let actual=adapted::Command::parse(words.clone());
        assert_eq!(format!("{actual:?}"),format!("{expected:?}"),"case {i} {words:?}");
    }
    println!("1000000 commands");
}
