// The private helpers are the unedited modules staged beside this driver.
#![allow(dead_code)]
mod error;
use contract_syntax::Span;

fn op<T: TryFrom<usize> + Into<u64>>(n: usize) {
    let width = std::mem::size_of::<T>() * 8;
    let (status, value) = match error::operand::<T>(n, Span::default(), |m| format!("past {m}")) {
        Ok(v) => (0, v.into()),
        Err(e) => {
            assert_eq!(e.id, contract_lower::OPERAND_LIMIT);
            (1, e.message.strip_prefix("past ").unwrap().parse().unwrap())
        }
    };
    println!("operand\t{width}\t{n}\t{status}\t{value}");
}

fn main() {
    println!("identity\t{}", contract_lower::compiler_identity());
    diagnostic_cases();
    warning_cases();
    // error.rs inline test uses u16::MAX, its successor, 1 << 32,
    // and two consecutive binds starting at 65_534.
    let mut seed = 0x1245_1139_u32;
    for n in [0, 1, 254, 255, 256, 65_534, 65_535, 65_536, (1 << 32) - 1, 1 << 32, usize::MAX]
        .into_iter().chain((0..12).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as usize
        }))
    {
        op::<u8>(n);
        op::<u16>(n);
        op::<u32>(n);
        op::<u64>(n);
    }
    for mut locals in [0, 1, 32767, 65534] {
        for _ in 0..2 {
            let before = locals;
            let at = error::next_local(&mut locals, Span::default()).map(u32::from).unwrap_or(u32::MAX);
            println!("local\t{before}\t{at}\t{locals}");
        }
    }
}

use contract_lower::{warning_rank as public, MAX_WARNINGS};
use error::LowerError;
mod warning_rank;
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn words(v: &[u32]) -> String {
    hex(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn make(id: &'static str, text: &str, at: Span) -> LowerError {
    error::err::<()>(id, text, at).unwrap_err()
}
fn diagnostic_cases() {
    for (id,m,s) in [
        ("", "", Span::default()),
        ("lower-syntax", "first [x] – 字", Span::point(10,9)),
        ("lower-operand-limit", "past 65535", Span::at(u32::MAX,12340,34567,19)),
        ("µ", "line\n\t2", Span::at(100,0,234,80)),
    ] {
        let d = make(id,m,s);
        let one = error::err_one(id,m,s);
        assert_eq!(one,[d.clone()]);
        let mut bytes = d.id.as_bytes().to_vec();
        let mid = bytes.len() as u32;
        bytes.extend_from_slice(d.message.as_bytes());
        let attrs = [0,mid,mid,bytes.len() as u32,s.source_id,s.line,s.col,s.end_col,0];
        println!("display\t{}\t{}\t{}\t{}\t{}",hex(id.as_bytes()),hex(m.as_bytes()),
            words(&attrs),hex(&bytes),hex(d.to_string().as_bytes()));
    }
    let mut max = u16::MAX;
    let e = error::next_local(&mut max,Span::default()).unwrap_err();
    println!("limit\t{}\t{}",hex(e.id.as_bytes()),hex(e.message.as_bytes()));
    let list = [
        ("a","m",Span::at(1,2,3,4)), ("a","m",Span::at(1,2,9,4)),
        ("a","m",Span::at(1,2,3,5)), ("a","m",Span::at(1,3,3,4)),
        ("a","m",Span::at(2,2,3,4)), ("a","M",Span::at(1,2,3,4)),
        ("b","m",Span::at(1,2,3,4)), ("a","m",Span::at(1,2,3,4))
    ].map(|(id,text,at)|make(id,text,at));
    for split in [0,3,list.len()] {
        for limit in [0,1,2,6,20] {
            let got=error::merge_refusals(list[..split].to_vec(),list[split..].to_vec(),limit);
            assert_eq!(got,error::distinct_errors(list.to_vec(),limit));
            emit_order("merge",&list,&got,split,limit);
        }
    }
    emit_order("merge",&[],&[],0,20);
}
fn emit_order(tag: &str, list:&[LowerError], got:&[LowerError], split:usize,limit:usize) {
    let mut data=Vec::new();
    let mut rows=Vec::new();
    for d in list {
        for s in [d.id,d.message.as_str()] {
            rows.push(data.len() as u32);
            data.extend_from_slice(s.as_bytes());
            rows.push(data.len() as u32);
        }
        let s=d.span;
        rows.extend([s.source_id,s.line,s.col,s.end_col,0]);
    }
    let order:Vec<u32>=got.iter().map(|e| list.iter().position(|d| d==e).unwrap() as u32).collect();
    println!("{tag}\t{}\t{}\t{split}\t{limit}\t{}",hex(&data),words(&rows),words(&order));
}
fn rank(id: &str, message: &str) {
    println!("rank\t{}\t{}\t{}\t{}\t{}\t{}\t{}", hex(id.as_bytes()),hex(message.as_bytes()),
        public::rank(id,message),public::web_only(id,message),public::information(id),
        public::one_scheme_site(id,message),public::one_scheme_close(id,message));
}
fn line(close: &str, sites: Vec<String>) {
    let mut data=Vec::new();
    let mut ends=Vec::new();
    for said in &sites {
        data.extend_from_slice(said.as_bytes());
        ends.push(data.len() as u32);
    }
    let result=public::one_scheme_line(close,&sites);
    println!("line\t{}\t{}\t{}\t{}",hex(close.as_bytes()),hex(&data),words(&ends),hex(result.as_bytes()));
}
fn warning_cases() {
    let source=include_str!("warning_rank.rs");
    for id in source.split("match id {").nth(1).unwrap().split("_ =>").next().unwrap()
        .split('"').skip(1).step_by(2) {
        rank(id,"");
        rank(&format!("{id}x"),"");
    }
    for id in ["lower-colour-one-scheme","forma-unreachable","style-undrawn","", "unrelated"] {
        for text in ["these ","these","a colour"] { rank(id,text); }
    }
    for m in ["", " blank on web too","blank on web too","x ships web (a), where it is blank",
        "x ships web (a) and linux (b), where it is blank", "x ships linux (a), where it is blank on web too",
        " ships web (, where it is blank) and linux", "x ships web (a) blank on web too", "æ ships , where it is blank"] {
        rank("lower-symbol-platform",m);
        rank("lower-symbol-alias",m);
    }
    for size in [0,1,19,20,21,32,48] {
        let ids=["lower-symbol-platform","lower-symbol-alias","other","lower-delete-row","lower-dialog-role"];
        let list:Vec<_>=(0..size).map(|i|make(ids[i%5]," blank on web too",Span::point(i as u32,0))).collect();
        let mut sorted=list.clone();
        warning_rank::keep_first(&mut sorted);
        emit_order("keep",&list,&sorted,0,MAX_WARNINGS);
    }
    // Read the three live fixture strings and their actual site lists.
    let tests=source.split("const SITE: &str =").nth(1).unwrap();
    let site=tests.split('"').nth(1).unwrap();
    for name in ["mixed","tokens","literal"] {
        let close=tests.split(&format!("let {name} = \"")).nth(1).unwrap().split('"').next().unwrap();
        let nums=tests.split(&format!("one_scheme_line({name}, &sites(&[")).nth(1).unwrap().split(']').next().unwrap();
        line(close,nums.split(", ").map(|s|site.replace(":4:9",&format!(":{s}:9"))).collect());
    }
    for close in ["","] ","these 2 tokens and colours stay","these 3 colours and tokens stay",
        "`contract build --json`","[x] each line above says how to repair it each line above says how to repair it",
        " (each token's line says its own repair)"] {
        for n in 1..=4 {
            line(close, ["a:1:2 warning [x]", "no separator", "é warning [µ]", "f:0:1 warning [z]"]
                [..n].iter().map(|s|s.to_string()).collect());
        }
    }
}
