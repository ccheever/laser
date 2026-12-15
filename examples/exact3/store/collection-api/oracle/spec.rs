fn words(x: &[u32]) -> Vec<u8> {
    x.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn spec(d: &Descriptor) -> Vec<u8> {
    let mut x = vec![u32::try_from(d.collections.len()).unwrap()];
    for c in d.collections {
        x.extend([
            c.id,
            c.holding as u32,
            c.shape,
            c.version,
            c.prefix_len as u32,
            u32::try_from(c.fields.len()).unwrap(),
        ]);
        for f in c.fields {
            x.extend([
                f.number,
                f.scalar as u32 + 1,
                f.nullable as u32,
                f.apart.is_some() as u32,
            ]);
        }
        x.push(u32::try_from(c.primary.len()).unwrap());
        x.extend(c.primary);
        x.push(u32::try_from(c.order.len()).unwrap());
        for p in c.order {
            x.extend([p.field, p.descending as u32]);
        }
    }
    x.push(u32::try_from(d.sources.len()).unwrap());
    for s in d.sources {
        x.extend([s.id, u32::try_from(s.collections.len()).unwrap()]);
        x.extend(s.collections);
    }
    [words(&[u32::try_from(x.len()).unwrap()]), words(&x)].concat()
}
