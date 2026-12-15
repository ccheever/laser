#[test]
fn components_oracle_project(){
    use contract_syntax::Instance;
    use std::io::Write;
    let mut out=std::fs::File::create(std::env::var_os("CL_PROJECT").unwrap()).unwrap();
    let words=|w:&[u32]|w.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let absent=u32::MAX;
    let file=contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
    let make=|rows:&[u32]|{
        let mut ex=contract_syntax::inline::expand(&file).unwrap();
        ex.instances=rows.chunks_exact(3).map(|r|Instance{component:r[1].to_string(),
            parent:(r[0]!=absent).then_some(r[0]),span:(r[2]!=absent).then_some(Span::point(r[2],1))}).collect();
        ex
    };
    let mut seed=99478u32;
    for n in 1..19u32{
        let mut a=vec![absent,0,absent];
        let mut b=a.clone();
        for i in 1..=n {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let row=[(seed>>12)%i,(seed>>8)%3,seed%4];
            a.extend(row);
            if n%2==0 || i<n {b.extend(row);}
        }
        if n%3==0 {a.extend([0,1,absent]);a.extend([0,1,absent]);b.extend([0,1,absent]);}
        let result=checked_instances(&make(&a),&make(&b));
        let ids:Vec<_>=result.iter().map(|i|i.map_or(absent,|x|x as u32)).collect();
        writeln!(out,"instances\t{}\t{}\t{}",words(&a),words(&b),words(&ids)).unwrap();
    }
    for name in ["", "#", "#1","p#1#2","a#4294967295","a#4294967296","a#+1","A#-1","abc#01","λ#000","a# 3","π","a#+","foo#1a"] {
        let base=name.rsplit_once('#').and_then(|(b,s)|s.parse::<u32>().ok().map(|_|b)).unwrap_or(name);
        writeln!(out,"base\t{name}\t{}",base.len()).unwrap();
    }
}
