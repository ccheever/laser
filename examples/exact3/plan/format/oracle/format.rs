// Records of the wrong width, checked by the stock conforms. Only the
// Rust answer and the inputs are kept; the test's own calls are unchanged.
pub fn arity(p: &Plan, ty: TypesId) {
    let mut f = std::fs::File::create("arity").unwrap();
    let short = Value::list(vec![Value::record(vec![Value::str("a")])]);
    let long = Value::list(vec![Value::record(vec![Value::str("a"), Value::str("A"), Value::str("x")])]);
    let exact = Value::list(vec![Value::record(vec![Value::str("a"), Value::str("A")])]);
    for v in [short, long, exact] {
        let mut data = ty.0.to_le_bytes().to_vec();
        data.push(v.conforms(p, ty).into());
        data.extend(v.to_bytes());
        for x in [p.encode(), data] {
            f.write_all(&u32::try_from(x.len()).unwrap().to_le_bytes()).unwrap();
            f.write_all(&x).unwrap();
        }
    }
}
