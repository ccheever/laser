    let mut out=vec![];
    let mut word=|v:u32|out.extend(v.to_le_bytes());
    let tuples=c.axes();
    word(tuples.map_or(u32::MAX,|v|v as u32));
    if let Some(n)=tuples{
        for t in 0..n {for &digit in c.digits(t).iter(){word(digit as u32)}}
        for token in &design.tokens{
            c.whens(token);
            for w in &token.whens{word(w.conds.iter().any(|(a,_)|c.under(a)) as u32)}
            for t in 0..n{
                let digits=c.digits(t);
                for base in [false,true] {
                    word(c.select(token,&digits,base).map_or(0,|k|k as u32+1));
                }
            }
        }
    }
    (out,c.errors)
}
