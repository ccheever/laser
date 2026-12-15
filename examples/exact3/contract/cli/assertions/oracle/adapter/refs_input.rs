fn reference_events(expr: &Expr) -> Vec<u8> {
    let mut events=Vec::new();
    for node in expr.walk() {
        let (tag,name)=match node {
            Expr::Ident(n,_) => (1,n.as_str()),
            Expr::Call(n,_,_) => (2,n.as_str()),
            _ => (0,"")
        };
        events.push(tag);
        events.extend_from_slice(&u32::try_from(name.len()).unwrap().to_le_bytes());
        events.extend_from_slice(name.as_bytes());
    }
    events
}
