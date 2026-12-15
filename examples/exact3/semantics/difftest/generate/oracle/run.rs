use crate::rng;
pub fn exercise() -> usize {
    let mut n = 0;
    for (count,size) in [
        (2000,Size::default()),
        (500,Size {states:8,derives:6,actions:6,depth:4,events:30,..Size::default()}),
        (108,Size {schedule:false,..Size::default()}),
        (108,Size {stale_reads:true,..Size::default()}),
        (108,Size {schedule:false,stale_reads:true,..Size::default()})] {
        for seed in (0..count).chain([12345,u64::MAX]) {
            for calls in [true,false] {
                let mut g=Gen::new(seed,&size);
                g.calls=calls;
                g.program();
                g.events();
                n+=1;
            }
        }
    }
    n
}
pub fn scan() -> usize {
    let mut total=0;
    let mut r=Rng::new(72);
    for i in 0..1_000_000 {
        let mut s=String::new();
        for _ in 0..r.below(12) {
            s.push_str(r.pick(&["."," = ","\r\n","\n","\r","\t","_","let"," ","a9","Zs","\u{2004}","0","\0","Ω","⛵","A","9Y","a.b","..","(a)", "s1 = ", "let = ", "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"]));
            if r.chance(1,8) { s.push(char::from_u32(r.below(256) as u32).unwrap()); }
        }
        reads::check(&s);
        total+=1;
        let bytes=[(i%256) as u8,r.below(256) as u8,r.below(256) as u8];
        if std::str::from_utf8(&bytes).is_err() {
            assert_eq!(crate::dt_ffi::dt_gen_names(&bytes,&mut [0;3]).unwrap(),u32::MAX,"{bytes:?}");
        }
    }
    total
}
pub fn examples() {
    for s in ["A", "", "a = 1", "x = b", "let = 1", "leT = three", "aa9b.b", ".a ab", "a9 x.aa.β9_z\r\n",
              "9A B", "Z_9 _8 _ 9 a", "let x = _9", "a = x\nx = a", "a = b.c + d.e", "a = a = z",
              "A@B[C]D^_\u{60}a{z}9a0z/0:9", "\u{2002}y = a\n\t z = y", "a = x.y\n  a.a = c()\r\n\n",
              "💙.dot 0m 9M a_9 foo.foo a a aa", "X = ", "A = Z", "X = y + x / y", "v = no_underscores9"] {
        reads::check(s);
        let mut row=format!("N x{}",crate::hex(s));
        for w in reads::original(s) {row.push(' '); row.push_str(&crate::hex(&w));}
        println!("{row}");
    }
}
