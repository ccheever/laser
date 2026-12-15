// Transport directory for the K manifest. Preserve the original ordering
// of all vectors and BTreeMap iterators. No quoting or hashing here.
fn pack_manifest(manifest: &EnvelopeManifest, slots: Option<&NamedSlotMap>) -> (Vec<u8>, Vec<u64>) {
    let mut s = vec![];
    let mut span = |v: &str| {
        let at = s.len() as u64;
        s.extend(v.as_bytes());
        ((v.len() as u64) << 32) | at
    };
    let mut m = vec![7; 7];
    for x in &manifest.linked_primitives {
        m.push(span(x))
    }
    m[1] = m.len() as u64;
    for x in &manifest.forma_tokens {
        m.push(span(x))
    }
    m[2] = m.len() as u64;
    let mut lists = vec![];
    let mut relocations = vec![];
    for c in &manifest.components {
        relocations.push(m.len() + 2);
        m.extend([
            span(&c.name),
            c.schema_hash,
            lists.len() as u64,
            c.props.len() as u64,
            c.slots.len() as u64,
        ]);
        for (k, v) in &c.props {
            lists.extend([span(k), span(v)])
        }
        for x in &c.slots {
            lists.push(span(x))
        }
    }
    m[3] = m.len() as u64;
    for x in &manifest.server_actions {
        m.push(span(x))
    }
    m[4] = m.len() as u64;
    for (a, params) in &manifest.server_action_params {
        relocations.push(m.len() + 1);
        m.extend([span(a), lists.len() as u64, params.len() as u64]);
        for (k, v) in params {
            lists.extend([span(k), span(v)])
        }
    }
    m[5] = m.len() as u64;
    if let Some(slots) = slots {
        for x in slots.keys() {
            m.push(span(x))
        }
    }
    let base = m.len() as u64;
    m[6] = base;
    for at in relocations {
        m[at] += base
    }
    m.extend(lists);
    (s, m)
}
