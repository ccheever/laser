// A synchronous projection of read-only Exact Plan tables. Preserve IDs and ranges.
use exact_plan::Plan;

pub fn view<'a>(
    p: &'a Plan,
    extra: &[String],
    exports: Option<&[String]>,
    resolve: impl Fn(&'a [u8]) -> &'a [u8],
) -> Vec<u8> {
    let mut tables: [Vec<u32>; 12] = Default::default();
    let mut data: Vec<u8> = Vec::new();
    for s in p
        .strings
        .iter()
        .chain(extra.iter().map(String::as_str))
        .chain(exports.iter().flat_map(|x| x.iter().map(String::as_str)))
    {
        tables[0].extend([
            u32::try_from(data.len()).unwrap(),
            u32::try_from(s.len()).unwrap(),
        ]);
        data.extend(s.as_bytes());
    }
    for t in &p.types {
        tables[1].extend([
            t.kind as u32,
            t.elem.map_or(u32::MAX, |e| e.0),
            t.fields.start,
            t.fields.len,
            t.name.0,
        ]);
    }
    for f in &p.fields {
        tables[2].extend([f.name.0, f.ty.0]);
    }
    for r in &p.sources {
        tables[3].extend([r.name.0, r.params.start, r.params.len, r.ty.0]);
    }
    for a in &p.source_params {
        tables[4].push(a.ty.0);
    }
    for m in &p.modules {
        tables[5].extend([
            m.source.0,
            m.extension.0,
            m.declared.0,
            m.send as u32,
            m.live as u32,
            m.substitute.0,
        ]);
    }
    for r in &p.fetches {
        tables[6].push(r.source.0);
    }
    for r in &p.resources {
        tables[7].push(r.source.0);
    }
    for t in &p.theme {
        tables[8].extend([t.name.0, t.role.0, t.kind as u32]);
    }
    for a in &p.actions {
        let body = resolve(p.code(a.body));
        tables[9].extend([
            u32::try_from(data.len()).unwrap(),
            u32::try_from(body.len()).unwrap(),
        ]);
        data.extend(body);
    }
    for i in 0..extra.len() {
        tables[10].push(u32::try_from(p.strings.len() + i).unwrap());
    }
    for i in 0..exports.unwrap_or_default().len() {
        tables[11].push(u32::try_from(p.strings.len() + extra.len() + i).unwrap());
    }
    pack(&tables, &data, exports.is_some())
}

pub fn pack(tables: &[Vec<u32>; 12], data: &[u8], present: bool) -> Vec<u8> {
    let mut words = vec![0u32; 26];
    words[25] = present as u32;
    for (i, (table, width)) in tables
        .into_iter()
        .zip([2, 5, 2, 4, 1, 6, 1, 1, 3, 2, 1, 1])
        .enumerate()
    {
        words[2 * i] = u32::try_from(words.len() * 4).unwrap();
        words[2 * i + 1] = u32::try_from(table.len() / width).unwrap();
        words.extend(table);
    }
    words[24] = u32::try_from(words.len() * 4).unwrap();
    u32::try_from(words.len() * 4 + data.len()).expect("packed Plan exceeds K slice width");
    let mut buf: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
    buf.extend(data);
    buf
}
