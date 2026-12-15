use contract_syntax::*;
fn sample(mut f: File) {
    let names: Vec<_> = f.components.iter().map(|c| c.name.clone()).collect();
    let app = f.vnext().and_then(|v| v.app.as_ref()).map(|a| a.root.clone());
    let result = normalize_merged(&mut f);
    let pos = if result.as_ref().is_err_and(|e| e.id == "syntax-app-unknown-root") {
        u32::MAX
    } else {
        f.components.first().map_or(0, |c| names.iter().position(|v| v == &c.name).unwrap() as u32)
    };
    println!("{} {} {}", pos, app.as_deref().unwrap_or("-"), if names.is_empty() { "-".into() } else { names.join(",") });
}
fn main() {
    let mut b = include_bytes!(concat!(env!("here"),"/inputs.bin")).as_slice();
    while !b.is_empty() {
        let sid = u32::from_le_bytes(b[0..4].try_into().unwrap());
        let n = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
        let s = std::str::from_utf8(&b[8..8+n]).unwrap();
        if let Ok(f)=parse_source_partial_raw(s,sid) { sample(f); } else { eprintln!("outer refusal {s:?}"); }
        b = &b[8+n..];
    }
    for i in 0..5 {
        let mut f = File::default();
        for name in ["Alpha","Beta","Beta","Gamma"] {
            f.components.push(Component{name:name.into(),..Default::default()});
        }
        f.names.vnext_mut().app = Some(AppDecl{root:["Alpha","Beta","Gamma","Unknown","β"][i].into(),capabilities:vec![],span:Span::point(2,1)});
        sample(f);
    }
}
