use toml::Value;

fn fixtures() -> Vec<(String, Vec<u8>)> {
    let mut suite: Vec<_> = toml_test_data::valid()
        .map(|t| (t.name().display().to_string(),t.fixture().to_vec()))
        .chain(toml_test_data::invalid().map(|t| (t.name().display().to_string(),t.fixture().to_vec())))
        .collect();
    suite.sort();
    suite
}

fn boundaries() -> Vec<(String,Vec<u8>)> {
    let mut cases = Vec::new();
    for n in [79,80,81,82] {
        cases.push(format!("a={}0{}", "[".repeat(n), "]".repeat(n)));
        cases.push(format!("{}x=1", "a.".repeat(n-1)));
    }
    for x in ["0x","0o","0b","0x+1","1e999","+nan","-nan","-inf","1e-324","0.0","-0.0",
        "9223372036854775807","9223372036854775808","-9223372036854775808","-9223372036854775809",
        "0x7fff_ffff_ffff_ffff","0x8000000000000000","0b1_0","0o7_0","2000-02-29","1900-02-29",
        "00:00","23:59:60.99999999999","12:00:00Z","2012-01-01t07:08-00:30","2000-01-01 12:00Z"] {
        cases.push(format!("a={x}"));
    }
    for x in ["a.b.c=1\n[a.b]", "a.b=1\n[a.c]","[a.b]\n[a]\nb.c=2","[[a]]\n[a.x]\n[[a]]\n[a.x]",
    "x=1\n\"\\u0078\"=2", "a={b=1,b=2}","'x'=false\nx=1","a={x=1}\na.b=2","[[x]]\n[x]","x=[]\n[[x]]",
    "a=0\na=bad","a=1\na=2\nb=]","a='é'\r\nb=\"\\xFF\"","\u{feff}a=true","x=1\ry=1","a=1_2.3_4e-0_2"]{
        cases.push(x.to_string());
    }
    cases.into_iter().enumerate().map(|(n,s)|(format!("edge{n}"),s.into_bytes())).collect()
}

fn fuzz(n:usize) -> Vec<(String,Vec<u8>)> {
    let templates = ["k=1","[a.b]\nx=0xAf","a=[1,2,3,]","s=\"hi\\t\"","a={k=true,b='x'}",
      "[[a]]\nx.y=1\n[[a]]\nx.y=2", "a=2000-02-29T12:34:56Z","a=-3.14e-2","a=0o755","a=false",
      "a='''\ntext\n'''","a=\"\"\"\nabc\\\n def\"\"\"","a=42\n#hello\nb=99\n","a=[{x=1},{x=2}]"];
    let alphabet=b"abc09_-.+ eETZ:=#[]{}\\\"',\t\r\n\0\x7f\xff";
    let mut seed=0x3ade91u32;
    let mut next=|len:usize|{
        seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;
        seed as usize%len
    };
    (0..n).map(|i|{
        let mut s=templates[next(templates.len())].as_bytes().to_vec();
        for _ in 0..=next(3) {
            let j=next(s.len()+1);
            let b=alphabet[next(alphabet.len())];
            match next(3) {
                0 if j<s.len()=>{s.remove(j);},
                1 if j<s.len()=>s[j]=b,
                _=>s.insert(j,b)
            }
        }
        (format!("fuzz{i}"),s)
    }).collect()
}

fn answer(s:&[u8])->Result<Value,i64>{
    let doc=std::str::from_utf8(s).map_err(|e|-1-e.valid_up_to() as i64)?;
    toml::from_str(doc).map_err(|e|e.span().map_or(-4294967298, |r|-1-r.start as i64))
}
