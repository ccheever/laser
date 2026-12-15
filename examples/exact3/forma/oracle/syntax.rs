//! Serialize the public design in source order, including locations and errors.
use exact_forma::{parse, At};
use std::{collections::BTreeSet, fs, path::Path};

fn num(dst: &mut Vec<u8>, n: u32) { dst.extend(n.to_le_bytes()); }
fn text(dst: &mut Vec<u8>, s: &str) {
    num(dst, s.len().try_into().unwrap());
    dst.extend(s.as_bytes());
}
fn entry(tag: u32, line: u32, col: u32) -> Vec<u8> {
    let mut dst = Vec::new();
    for n in [0, tag, line, col] { num(&mut dst,n); }
    dst
}
fn name(tag: u32, at: &At<String>) -> Vec<u8> {
    let mut dst=entry(tag, at.line, at.col);
    text(&mut dst, &at.value);
    dst
}
fn value(dst: &mut Vec<u8>, at: &At<String>) {
    num(dst, at.col);
    text(dst, &at.value);
}
fn range(dst: &mut Vec<u8>, bounds: &Option<(String,String)>) {
    num(dst, bounds.is_some() as u32);
    if let Some((a,b))=bounds { text(dst,a); text(dst,b); }
}
fn pairs(dst: &mut Vec<u8>, list: &[(String,String)]) {
    for (key,v) in list { text(dst,key); text(dst,v); }
}
fn answer(src: &str) -> (u32,Vec<u8>) {
    let mut rows=Vec::new();
    let mut status=0;
    match parse(src) {
        Err(errors) => {
            status=1;
            for e in errors {
                let tag=match e.id {
                    "forma-header"=>100,"forma-indent"=>101,"forma-block"=>102,
                    "forma-syntax"=>103,"forma-component"=>104,id=>panic!("{id}"),
                };
                let mut row=entry(tag,e.line,e.col);
                row.extend(e.message.as_bytes());
                rows.push(row);
            }
        }
        Ok(d) => {
            // Design does not keep a position for its header or exports block.
            let line=|word:&str| src.lines().position(|s|s.strip_prefix(word)
                .is_some_and(|rest| rest.is_empty() || rest.trim_start().len()<rest.len() || rest.starts_with("//")))
                .unwrap() as u32 + 1;
            let mut head=entry(1,line("forma"),1);
            text(&mut head,&d.name);
            rows.push(head);
            for a in d.axes {
                let mut row=name(2,&a.name);
                num(&mut row,a.under_dark as u32);
                for v in a.values { text(&mut row,&v); }
                rows.push(row);
            }
            for dial in d.dials {
                let mut row=name(3,&dial.name);
                num(&mut row, match dial.kind.name() { "color"=>0,"length"=>1,"number"=>2,_=>unreachable!() });
                value(&mut row,&dial.value);
                range(&mut row,&dial.range);
                pairs(&mut row,&dial.meta);
                rows.push(row);
            }
            for (tag,ts) in [(4,d.tokens),(5,d.icons),(6,d.params)] {
                for token in ts {
                    let mut row=name(tag,&token.name);
                    if let Some(kind)=token.kind { text(&mut row,&kind); } else { num(&mut row,u32::MAX); }
                    value(&mut row,&token.value);
                    pairs(&mut row,&token.meta);
                    rows.push(row);
                    for w in token.whens {
                        let mut row=entry(11,w.line,w.col);
                        value(&mut row,&w.value);
                        pairs(&mut row,&w.conds);
                        rows.push(row);
                    }
                }
            }
            if let Some(ex)=d.exports {
                rows.push(entry(7,line("exports"),1));
                for a in ex { rows.push(name(10,&a)); }
            }
            for c in d.components {
                rows.push(name(8,&c.name));
                for p in c.params {
                    let mut row=name(9,&p.name);
                    text(&mut row,&p.kind);
                    value(&mut row,&p.value);
                    range(&mut row,&p.range);
                    pairs(&mut row,&p.meta);
                    rows.push(row);
                }
            }
            rows.sort_by_key(|r|u32::from_le_bytes(r[8..12].try_into().unwrap()));
        }
    }
    let mut out=vec![];
    for mut r in rows {
        let size=r.len() as u32;
        r[..4].copy_from_slice(&size.to_le_bytes());
        out.extend(r);
    }
    (status,out)
}

fn inputs() -> BTreeSet<String> {
    let mut inputs: BTreeSet<String> = include!("inputs/fmt_cases.rs");
    for folder in ["tests/corpus", "tests/fmt", "tests/reference/apps/theme-fixture"] {
        for f in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)).unwrap() {
            let path=f.unwrap().path();
            if path.extension().is_some_and(|s|s=="forma") {
                inputs.insert(fs::read_to_string(path).unwrap());
            }
        }
    }
    for src in ["", "  \tx\n  a\n\tz\n","forma 9x\n  z\ntheme etc\ntheme\ntheme\nz\n",
        "forma p\naxes\n  a=b|c under scheme=light\n  a|b\n  x=8\n   x=y\n",
        "forma p\ndials\n  x: color = red\n  n:number=4 in 0 .. 6 label=\"hi there\"\n  y: length = 3px\n",
        "forma p\ndials\n  x\n  x:k=1\n  1:x=0\n  x: =1\n  x:x=\n  x:x=y in z\n  q:x=y in ..hi\n",
        "forma p\ndials\n  x:color=red step=1 y\n  y:color=red step=\"\\q\"\n",
        "forma p\ntheme\n  x = ok\n    when a = b c = d: gold\n  z = missing=v\n  -exact-red = red\n",
        "forma p\ntheme\n  x = y\n    weird\n    when a: b\n    when a=b: \n     when c=d:z\n  when a=b: x\n",
        "forma p\ntheme\n  ! = val\n    no\n t=9\n  a\n  b=foo label=\"\\u\"\nexports\n  !\n",
        "forma p\nparams\n  x=bad\n  X.y:t=a\n  path/app.contract#X.y=blue\n    when night=on: red\n",
        "forma p\ncomponent A\n  params\n    a:foo=bar label=\"x y\"\n    b:color=red in 0..1\nparams\n  A.a=x\n",
        "forma p\ncomponent A\n  params\n    a:t=v\n    a:t=v\n      when a=b: c\n   b:t=v\n  other\ncomponent A\n",
        "forma p\ncomponent\ncomponent !\ncomponent A\n  other\ncomponent B\n  params\ncomponent C\n",
        "forma p\ncomponent A\n  params\n  params\ncomponent A\n  params\n",
        "forma p\nexports\nicons\n  x=icon(svg \"//\")\n","forma p\ntheme\n  a = x\n\tb\n   when x=y: z\n"] {
        inputs.insert(src.to_owned());
    }
    inputs.insert(format!("forma p\ntheme\n  {} = x\n", "é".repeat(600)));
    for src in ["forma 8x\n", "forma p\naxes\n  mode\u{2003} = a\u{2003} | b\n",
        "forma p\ntheme\n  x=y\n    z\n    wrongmode=dark: y\n",
        "forma p\ncomponent Map\n  params\n    when : number = 1\n"] {
        inputs.insert(src.to_owned());
    }
    let mut seed=14u32;
    for i in 0..24 {
        seed=seed.wrapping_mul(1103515245).wrapping_add(12345);
        inputs.insert(format!("forma f{i}\naxes\n  tone = dark|light\ntheme\n  x.y = #{seed:08x} label=\"name {i}\"\n    when tone=dark: {seed}\nexports\n  x.y\n"));
    }
    for s in inputs.clone() {
        if let Ok(formatted)=exact_forma::format(&s) { inputs.insert(formatted); }
    }
    inputs
}
fn main() {
    for s in inputs() {
        let (status,data)=answer(&s);
        let mut row=vec![];
        text(&mut row,&s);
        num(&mut row,status);
        num(&mut row,data.len() as u32);
        row.extend(data);
        for b in row { print!("{b:02x}"); }
        println!();
    }
}
