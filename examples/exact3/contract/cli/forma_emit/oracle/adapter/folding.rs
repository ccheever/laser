// Marshal the checked folding in source order. Visibility, role spelling,
// light/dark selection and token allocation belong to the K consumer.
fn folding_fields(f: &exact_forma::Folding, source: &str, target: &str) -> Vec<u8> {
    use exact_forma::{Folded, Host};
    let vocab = contract_lower::forma_vocab();
    let mut fields = vec![source.to_owned()];
    for axis in &f.design.axes {
        fields.push(axis.name.value.clone());
        fields.extend(axis.values.iter().cloned());
        fields.push(String::new());
    }
    let prefix = fields.len();
    fields.push(target.into());
    fields.push(if f.design.exports.is_some() { "E" } else { "" }.into());
    if let Some(exports) = &f.design.exports {
        fields.extend(exports.iter().map(|x| x.value.clone()));
    }
    fields.push(String::new());
    for (t, _) in f.tokens.iter().zip(&f.design.tokens) {
        fields.extend([
            t.name.clone(),
            t.kind.name().into(),
            if t.role.is_some() { "R" } else { "" }.into(),
            t.role.clone().unwrap_or_default(),
        ]);
        for v in &t.values {
            match v.color() {
                Some(c) => {
                    let (tag, role) = match c {
                        Folded::Host(Host::Role(row)) => ("R", row.as_str()),
                        Folded::Host(Host::Platform(..)) => ("P", ""),
                        _ => ("", ""),
                    };
                    let [light, dark] = exact_forma::fallback(c, &vocab).unwrap_or_default();
                    fields.extend([c.css(), tag.into(), role.into(), light, dark]);
                }
                None => {
                    fields.push(outside(v, &vocab));
                    fields.extend([String::new(), String::new(), String::new(), String::new()]);
                }
            }
        }
    }
    crate::fe::packet(
        f.tuples,
        prefix,
        &fields.iter().map(String::as_str).collect::<Vec<_>>(),
    )
}
