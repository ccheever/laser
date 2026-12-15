#[path="bindings/forma.rs"] mod k;
fn layout(src:&str)->(u32,Vec<u8>) {
    match exact_forma::format(src) {
        Ok(output)=>(0,output.into_bytes()),
        Err(errors)=>{
            let mut data=vec![];
            for e in errors {
                let tag=match e.id {
                    "forma-header"=>100,"forma-indent"=>101,"forma-block"=>102,
                    "forma-syntax"=>103,"forma-component"=>104,"forma-fmt"=>105,
                    id=>panic!("{id}"),
                };
                for n in [e.message.len() as u32+16,tag,e.line,e.col] {num(&mut data,n);}
                data.extend(e.message.as_bytes());
            }
            (1,data)
        }
    }
}
fn check(s:&str)->usize {
    let mut lines=[0;4096]; let mut words=[0;8192]; let mut tmp=[0;8192];
    let mut tape=[0;32768]; let mut out=[0;32768];
    let mut failed=0;
    for (i, expected) in [answer(&s),layout(&s)].into_iter().enumerate() {
        let r=if i==0 {
            k::forma_parse(s.as_bytes(),&mut lines,&mut words,&mut tmp,&mut out)
        } else {
            k::forma_format(s.as_bytes(),&mut lines,&mut words,&mut tmp,&mut tape,&mut out)
        };
        match r {
            Ok(n) if (n>>32) as u32==expected.0 && &out[..n as u32 as usize]==expected.1=>{},
            other=>{
                failed+=1;
                println!("DIFF {i} {other:?} status {} {s:?}",expected.0);
                let n=other.unwrap_or(0) as u32 as usize;
                println!("rust {:?}\nk {:?}",String::from_utf8_lossy(&expected.1),String::from_utf8_lossy(&out[..n.min(out.len())]));
            }
        }
    }
    failed
}
fn main() {
    let bases=[
        "forma p\naxes\n  foo = a | b under scheme = dark\n",
        "forma p\ncomponent C\n  params\n    radius: length = 4px in 0 .. 12 label=\"size\"\n    y: color = red\nparams\n  C.y = x\n",
        "forma p\ntheme\n  foo: color = #abc label=\"a\\tb\"\n     when x = y z=red: #123\n  z = color-mix(x, y)\nexports\n  foo\n  z\n",
        "forma p\ndials\n  scale: number = 2 in 1..3 priority=2\n  bg: color = rgb(11,22,33)\n",
        "// banner\nforma p\n\n// comment\ntheme\n  // before\n  z = blue   // bang\n  // after\n// end\n",
        "forma p\nicons\n  logo = icon(svg \"http://abc\")\n    when a=b: icon(aa)\n",
    ];
    let choices=["","\n","\t"," ","    ","\r\n","\u{2003}","'","\"","\\","\\q","//","/","#","=","x=2",":","(",")","|","..","©","☃","_","in","a.b"," under "," when ","\n  when b=x: c\n","\ncomponent C\n  params\n","\n  params\n","\n  x = y\n"," @ ","\0","\u{7f}","\u{b}","f(\n\"x\")","((()))","\r","\u{85}"];
    let mut seed=1773u32;
    let mut rng=|| { seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize };
    let mut fail=0;
    let mut n=0;
    for base in bases {
        for _ in 0..166667 {
            let mut s=base.to_owned();
            for _ in 0..1+rng()%3 {
                let a=rng()%s.len();
                let b=(a+rng()%4).min(s.len());
                if s.is_char_boundary(a)&&s.is_char_boundary(b) { s.replace_range(a..b,choices[rng()%choices.len()]); }
            }
            n+=1;
            fail+=check(&s);
            if fail!=0 {break;}
        }
        if fail!=0 {break;}
    }
    println!("{} comparisons, {fail} failures",2*n);
}
