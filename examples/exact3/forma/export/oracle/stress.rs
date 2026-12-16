extern crate export_k as k;

// The containing example exposes the private readers of the stock crate.
fn main() {
    use crate::{export as e, export_dials as d, export_kinds as kinds};
    use serde_json::json;
    let mut seed=1717u64;
    let mut counts=std::collections::BTreeMap::new();
    let mut out=vec![0;131072];
    let mut tape=vec![0;131072];
    let mut words=vec![0;32768];
    let mut err=vec![0;8192];
    let mut stack=vec![0;32768];
    let parts=["","a","A","\0","(",")","\r\n","\t","😀","'a,b'","\"","=","\u{2002}","a.a","_","--","1e2","\\",", ",",","β","()","x(,y)"];
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x=seed>>32;
        let a=parts[(seed as usize>>6)%parts.len()];
        let b=parts[(x as usize>>8)%parts.len()];
        let mut text=format!("{a}{x}{b}");
        if i%4096==0 {text=a.repeat(256)}
        if i%31==0 {text=char::from(i as u8).to_string()}
        let mut check=|name:&str,input:&str,ok:bool|{
            assert!(ok,"entry {name} iteration {i} seed {seed} input {input:?}");
            *counts.entry(name.to_owned()).or_insert(0u64)+=1;
        };
        let context=match seed%5{
            0=>format!("{text}, light"),1=>format!("a={text}, b={b}, dark"),
            2=>format!("={text}, light"),3=>format!("{a}={b}, {text}"),_=>text.clone()
        };
        let n=k::forma_export_named(context.as_bytes(),&mut out).unwrap();
        check("named",&context,out[..n as usize]==samples::named(&context));
        let src=if i%2==0{format!("light-dark({text}, {b})")}else{format!("{a}light-dark({text}, {b}){a}")};
        for dial in [false,true]{
            let mut want=vec![];
            if let Some(pair)=if dial{Some(d::sides(&src))}else{e::sides_of(&src)}{
                for s in pair{samples::field(&mut want,s.as_bytes())}
            }
            let n=k::forma_export_sides(src.as_bytes(),dial,&mut out).unwrap();
            check(if dial{"dial_sides"}else{"sides_of"},&src,out[..n as usize]==want);
        }
        check("names",&src,k::forma_export_names(src.as_bytes(),b.as_bytes()).unwrap()==d::names(&src,b));
        let n=k::forma_export_lines(src.as_bytes(),&mut words).unwrap();
        let mut at=0;
        let lines=src.split('\n').map(|line|{let start=at;at+=line.len()+1;u32::try_from(start).unwrap()});
        check("lines",&src,lines.eq(words[..n as usize].iter().copied()));
        let mut want=vec![];
        for s in kinds::members(&src){samples::field(&mut want,s.as_bytes())}
        let n=k::forma_export_members(src.as_bytes(),&mut out).unwrap();
        check("members",&src,out[..n as usize]==want);
        let css=match x%8 {
            0=>format!("#{x:08x}"),1=>format!("rgb({} {} {} / 0.{x})",x%256,(x>>8)%256,(x>>16)%256),
            2=>format!("color(display-p3 0.{x} 0 1)"),3=>format!("oklab(0.{x} 0 0)"),
            4=>format!("rgb({text})"),5=>format!("#{:06x}",x&0xffffff),
            6=>format!("hsl({} 0% 0%)",x%360),_=>text.clone()
        };
        want.clear();
        if let Some(w)=d::read_css(&css){samples::cwide(&mut want,w)}
        let n=k::forma_export_read_css(css.as_bytes(),&mut out).unwrap();
        check("read_css",&css,out[..n as usize]==want);
        let other=if i%3==0{css.as_str()}else{"red"};
        check("same_css",&css,k::forma_export_same_css(css.as_bytes(),other.as_bytes()).unwrap()==d::same(&css,other));
        let curve=match seed%6{
            0=>format!("cubic-bezier(0.{x},-0,1e-3,1)"),1=>format!("cubic-bezier(1,{a},{b},{text})"),
            2=>format!(" cubic-bezier({x},\n 0, 1, -1) "),3=>format!("cubic-bezier({x}, 1, 0)"),
            4=>["linear","ease","ease-in","ease-out","ease-in-out"][(x%5) as usize].into(),
            _=>format!("cubic-bezier({a},NaN,-inf,inf)")
        };
        let n=k::forma_export_curve(curve.as_bytes(),&mut out).unwrap();
        let expected=kinds::keyword_curve(&curve).or_else(||kinds::bezier(&curve));
        check("curve",&curve,expected.map_or(n==0,|v|n==32&&v.iter().enumerate().all(|(j,y)|{
            let z=f64::from_le_bytes(out[j*8..j*8+8].try_into().unwrap());
            y.to_bits()==z.to_bits()||(y.is_nan()&&z.is_nan())
        })));
        let key=serde_json::to_string(&context).unwrap();
        let mut doc=match x%6 {
            0=>format!(r##"{{"modifiers":{{"mode":{{"contexts":{{{key}:[]}}}}}},"resolutionOrder":[{{"$ref":"#/sets/exact"}},{{"$ref":"#/modifiers/mode"}}]}}"##),
            1=>json!({"sets":{"exact":{"sources":[{"$extensions":{"exact":{"export":"forma-dtcg/1","digest":text,"contexts":{}}}}]}},"modifiers":{"mode":{"contexts":{}}}}).to_string(),
            2=>format!("[{key},{{\"value\":{x}}}]"),3=>format!("{{{key}:\n[true,false,null]}}"),
            4=>format!("{{{key}:{}",char::from(i as u8)),_=>format!("{}{}{}","[".repeat(i%132),key,"]".repeat(i%132))
        };
        if i%17==0{doc.pop();}
        let n=k::forma_import_json(doc.as_bytes(),false,&mut words,&mut err,&mut tape).unwrap() as usize;
        let data=&tape[..n];
        let valid=data[..4]==[0;4];
        let owned=valid&&{let _=k::forma_export_context_map(data,&mut out).unwrap();out[0]!=0};
        check("is_own",&doc,owned==e::is_own(&doc));
        let digest=if valid{
            let size=k::forma_export_metadata(data,&mut out).unwrap() as usize;
            (out[0]!=0).then(||std::str::from_utf8(&out[8..size]).unwrap())
        }else{None};
        check("digest",&doc,digest==e::digest(&doc).as_deref());
        let mut raw=vec![0;4];
        let value=json!([text,{"k":x},null,[a,b]]);
        samples::json_wire(&value,&mut raw);
        let n=k::forma_export_pretty(&raw,&mut stack,&mut out).unwrap() as usize;
        check("pretty",&doc,&out[..n]==format!("{}\n",serde_json::to_string_pretty(&value).unwrap()).as_bytes());
        let target=match i%7 {
            0=>"#/sets/absent",1=>"#/sets/again",2=>"#/sets/a~1b",3=>"#/sets/a~0b",
            4=>"#/sets/exact",5=>"#/sets/bad~2",_=>"#/sets/0"
        };
        let leaf=json!({(text.clone()):{"$value":x}});
        let resolver=json!({
            "sets":{"exact":{"sources":[leaf]},"again":{"sources":[{"$ref":"#/sets/again"}]},
                "a/b":leaf,"a~b":leaf,"0":leaf},
            "modifiers":{"mode":{"contexts":{(context.clone()):[{"$ref":target},leaf]}}},
            "resolutionOrder":[{"$ref":"#/sets/exact"},{"$ref":"#/modifiers/mode"}]
        });
        raw.clear();
        raw.resize(4,0);
        samples::json_wire(&resolver,&mut raw);
        let n=k::forma_export_context_map(&raw,&mut out).unwrap() as usize;
        check("context_map",&context,out[..n]==samples::contexts(&resolver));
        let limit=u32::try_from(x%48).unwrap();
        let mut state=[0;4];
        k::forma_work_begin(&mut state,u64::from(limit)).unwrap();
        let n=k::forma_export_tokens(&raw,&mut state,&mut tape,&mut out).unwrap() as usize;
        let n_resolved=n;
        let mut actual=out[..n].to_vec();
        actual.extend((u64::from(limit)-state[1]).to_le_bytes());
        let expected=samples::tokens(&resolver,limit);
        if actual!=expected {panic!("iteration {i} seed {seed} credit {limit} input {resolver} K {actual:?} Rust {expected:?}")}
        check("tokens",&context,actual==expected);
        let mut raw=vec![0;4];
        for key in [a,b,a,&text]{samples::field(&mut raw,key.as_bytes())}
        let mut rows=[k::ExportSymbol::default();9];
        let n=k::forma_export_unique(&raw,&mut rows,&mut tape).unwrap() as usize;
        let mut distinct=vec![];
        let mut names=vec![];
        for key in [a,b,a,&text]{
            if !distinct.contains(&key){distinct.push(key);samples::field(&mut names,key.as_bytes())}
        }
        let ordinals=distinct.iter().enumerate().all(|(i,key)|k::forma_export_ordinal(&raw,key.as_bytes(),&rows).unwrap() as usize==i+1);
        check("distinct",&text,names==tape[..n]&&ordinals);
        let book=if out[0]==0{&out[..n_resolved]}else{&[0u8;4][..]};
        let m=k::forma_export_catalogue(book,&mut rows,&mut tape,&mut err).unwrap() as usize;
        let mut first=0;
        let mut last=0;
        let mut ok=true;
        if book.len()>4{
            let at=8+context.len();
            ok=tape[..m]==book[4..at];
            let mut p=at+4;
            while p<book.len(){
                let width=u32::from_le_bytes(book[p..p+4].try_into().unwrap()) as usize;
                if &book[p+4..p+4+width]==text.as_bytes(){
                    last=(p+4+width) as u32;
                    if first==0{first=last}
                }
                p=u32::from_le_bytes(book[p+8+width..p+12+width].try_into().unwrap()) as usize;
            }
        }
        let lookup=|last|k::forma_export_symbol(book,context.as_bytes(),text.as_bytes(),last,&rows).unwrap();
        check("catalogue",&context,ok&&lookup(false)==first&&lookup(true)==last);
        if i<256 {
            let bytes=[i as u8,b'=',b'x',b',',b' ',b'd',b'a',b'r',b'k'];
            let n=k::forma_export_named(&bytes,&mut out).unwrap();
            let expected=std::str::from_utf8(&bytes).map(samples::named).unwrap_or_else(|_|vec![0;4]);
            check("tag_bytes",&format!("{bytes:?}"),out[..n as usize]==expected);
        }
    }
    println!("{}",serde_json::to_string(&counts).unwrap());
}
