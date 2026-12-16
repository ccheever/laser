// Compare complete results after the syntax loan, including refusal text.
#[path="abi/forma_edit.rs"] mod fe;
fn main(){
    let mut state=0x473a923eu32;
    let mut pick=|n:usize| {
        state^=state<<13;
        state^=state>>17;
        state^=state<<5;
        state as usize%n
    };
    let mut ok=[0usize;2];
    let mut dst=[0u8;4096];
    for _ in 0..1_000_000 {
        let mut lines=vec![["component C","  component C","component C // comment"][pick(3)]];
        let mut spans=vec![0,1,1];
        let mut names=String::from("C");
        let mut param=|lines:&mut Vec<&'static str>,name:char,line:&'static str|{
            lines.push(line);
            names.push(name);
            spans.extend([1,lines.len() as u32,1]);
        };
        if pick(3)==0{lines.push(["","   // π","//","\t","\u{a0}"][pick(5)])}
        if pick(4)!=0{
            lines.push(["  params","  params:","  params: // comment","   params","\tparams","  invalid","    params"][pick(7)]);
            if pick(4)==0{param(&mut lines,'n',"    n: length = \"12\"")}
            if pick(6)!=0{param(&mut lines,'a',"    a: length = \"1\"")}
            if pick(3)==0{param(&mut lines,'b',"    b: color = \"red\"")}
        }
        for _ in 0..pick(5) {
            lines.push(["","  ","    // comment","// α","\u{a0}","  x = 1","   // a","\t// x"][pick(8)]);
        }
        if pick(3)==0{
            lines.push("component D");
            spans.extend([0,lines.len() as u32,1]);
            names.push('D');
        }
        lines.push(["  view:","  view // ok","    view","\u{a0}view","view","  view","   view:","    x","  view: // more"][pick(9)]);
        if pick(4)==0{lines.push("    x")}
        if pick(3)==0{lines.truncate(spans[spans.len()-2] as usize)}
        let sep=if pick(4)==0{"\r\n"}else{"\n"};
        let mut text=lines.join(sep);
        if pick(2)==0{text.push_str(sep)}
        let file=projected::loan(names.as_bytes(),&spans);
        let mut p=ParamLine{component:if pick(10)==0{"X"}else{"C"}.into(),name:"n".into(),kind:"length".into(),default:"\"1\"".into(),attrs:vec![]};
        if pick(3)==0{p.attrs.push(("step".into(),"\"λ\"".into()))}
        let mut data=vec![];
        for s in [&p.component,&p.name,&p.kind,&p.default].into_iter().chain(p.attrs.iter().flat_map(|(k,v)|[k,v])){
            data.extend((s.len() as u32).to_le_bytes());
            data.extend(s.bytes());
        }
        for (i,expected) in [projected::add(&file,&text,&p),projected::remove(&file,&text,&p.component,"a")].into_iter().enumerate(){
            let n=if i==0{fe::cli_fe_add_line(text.as_bytes(),names.as_bytes(),&spans,&data,&mut dst)}
                else{fe::cli_param_change(text.as_bytes(),names.as_bytes(),&spans,p.component.as_bytes(),b"a",b"",b"",b"",false,&mut dst)}.unwrap();
            assert!((1..=dst.len() as i64).contains(&n),"{text:?} {spans:?} {i} {n}");
            ok[i]+=usize::from(expected.is_ok());
            assert_eq!(dst[0],u8::from(expected.is_err()),"{text:?} {spans:?} {i} {expected:?}");
            assert_eq!(std::str::from_utf8(&dst[1..n as usize]).unwrap(),expected.unwrap_or_else(|e|e),"{text:?} {spans:?} {i}");
        }
    }
    println!("{} {}",ok[0],ok[1]);
}
