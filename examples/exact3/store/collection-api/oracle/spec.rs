fn words(x: &[u32]) -> Vec<u8> {
    x.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn spec(d: &Descriptor) -> Vec<u8> {
    let mut x = vec![d.collections.len() as u32];
    for c in d.collections {
        x.extend([
            c.id,
            c.holding as u32,
            c.shape,
            c.version,
            c.prefix_len as u32,
            c.fields.len() as u32,
        ]);
        for f in c.fields {
            x.extend([
                f.number,
                f.scalar as u32 + 1,
                f.nullable as u32,
                f.apart.is_some() as u32,
            ]);
        }
        x.push(c.primary.len() as u32);
        x.extend(c.primary);
        x.push(c.order.len() as u32);
        for p in c.order {
            x.extend([p.field, p.descending as u32]);
        }
    }
    x.push(d.sources.len() as u32);
    for s in d.sources {
        x.extend([s.id, s.collections.len() as u32]);
        x.extend(s.collections);
    }
    [words(&[x.len() as u32]), words(&x)].concat()
}
