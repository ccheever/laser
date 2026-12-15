#![allow(dead_code)]
include!("inputs/diagnostic.rs");
#[path = "../src/lex.rs"] mod lex;
#[path = "../src/component.rs"] mod component;
#[path = "../src/syntax.rs"] mod syntax;

type Pair = (String, String);
fn emit(name: &str, a: &[Pair], b: &[Pair]) {
    let all: Vec<_> = a.iter().chain(b).cloned().collect();
    let mut row = vec![name.len() as u8, syntax::param_name(name) as u8,
        syntax::role_spelling(name).is_some() as u8, syntax::same_conds(a,b) as u8,
        a.len() as u8, all.len() as u8];
    row.extend_from_slice(name.as_bytes());
    let mut text = Vec::new();
    for (k,v) in &all {
        row.push(text.len() as u8);
        text.extend_from_slice(k.as_bytes());
        row.push(text.len() as u8);
        text.extend_from_slice(v.as_bytes());
        row.push(text.len() as u8);
    }
    assert!(text.len()<256);
    row.push(text.len() as u8);
    row.extend(text);
    for pair in syntax::conds_key(&all) {
        row.push(all.iter().position(|p| std::ptr::eq(p, pair)).unwrap() as u8);
    }
    for b in row { print!("{b:02x}"); }
    println!();
}
fn main() {
    let names = ["", "-exact-ink", "-exact-1", "-exact-", "Post.size", "Post", "x#p.q",
        "a.b#p.q", "#a.b", "@org/file-2.contract#Post_Button.fill-x", "x.y.z",
        "name#a.b#c.d", "x#p.q.r", "bad!#p.q", "é.x", "x._", "a.", "x.1", "a/.b", "a.b/c"];
    let a = vec![("c".into(),"b".into()),("x".into(),"9".into()),("c".into(),"b".into())];
    let b = vec![a[1].clone(),a[1].clone(),a[0].clone()];
    emit("A.x", &a, &b);
    emit("A.x", &a[..2], &[a[1].clone(),a[1].clone()]);
    emit("x", &a, &a[..2]);
    emit("a.b", &a[..1], &a[1..2]);
    let mut seed=118u32;
    for i in 0..60 {
        let n=i%13;
        let a: Vec<Pair>=(0..n).map(|_| {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let v=["x","x1","", "é","💡","X"];
            (v[seed as usize%6].into(),v[(seed as usize/7)%6].into())
        }).collect();
        let mut b:Vec<_>=a.iter().rev().cloned().collect();
        if i%3==1 && n>0 { b[0].0="v".into(); }
        emit(names[i%names.len()], &a, &b);
    }
}
