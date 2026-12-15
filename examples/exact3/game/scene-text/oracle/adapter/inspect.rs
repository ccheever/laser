fn subpath(path: &str, name: &str, index: i64) -> String {
    let mut buf = vec![0; path.len() + name.len() + 24];
    let n = st_k::st_subpath(path.as_bytes(), name.as_bytes(), index, &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    String::from_utf8(buf).unwrap()
}
fn scan(desc: &Desc, files: [&[(String, String)]; 2], compare: bool, data: &mut [Vec<u8>; 2]) -> bool {
    let mut job = st_k::StScan::default();
    let mut rows = Vec::new();
    let mut near = Near::new(0, Seeds::default());
    let mut found = None;
    let mut checked = Checked::default();
    let mut ok = true;
    loop {
        let op = st_k::st_scan(&mut job, compare, rows.len().try_into().unwrap(), ok).unwrap();
        let side = job.side as usize;
        let row = job.row as usize;
        match op {
            1 => {
                near = Near::new(0, Seeds::default());
                rows = trees(files[side]);
            }
            2 => {
                let (_, role, ty, _, _) = &rows[row];
                found = desc.tool(*role, ty, &near).ok();
                ok = found.is_some();
            }
            3 => {
                let (file, role, ty, key, v) = &rows[row];
                let (node, qualified) = found.take().unwrap();
                let source = &files[side][*file];
                visit(desc, node, "", v, &subpath(ty, key, -1), (*role as u32, qualified, key),
                      &source.0, &source.1, &mut data[side]);
            }
            4 => {
                let (node, _) = found.take().unwrap();
                let mut ctx = Ctx::new(desc, Err("no parameters"), &near);
                ctx.tables = true;
                checked = Checked::default();
                ctx.value(node, "", &rows[row].4, &mut String::new(), &mut checked);
                ok = ctx.faults.is_empty();
            }
            5 => project(&mut data[side], &rows[row].2, &rows[row].3, &checked),
            6 => return true,
            7 => return false,
            _ => unreachable!(),
        }
    }
}
pub(crate) fn values(desc: &Desc, files: &[(String, String)]) -> String {
    let mut data = [vec![], vec![]];
    assert!(scan(desc, [files, &[]], false, &mut data));
    let [mut out, _] = data;
    let mut end = [0; 2];
    let n = st_k::st_projection(
        &[],
        0,
        &[],
        &[],
        &[],
        &[],
        &[],
        false,
        out.is_empty(),
        true,
        &mut end,
    )
    .unwrap();
    out.extend_from_slice(&end[..n.try_into().unwrap()]);
    String::from_utf8(out).unwrap()
}

fn visit(
    desc: &Desc,
    node: u32,
    unit: &str,
    v: &Value,
    path: &str,
    id: (u32, &str, &str),
    file: &str,
    source: &str,
    out: &mut Vec<u8>,
) {
    let (kind, item) = match desc.node(crate::describe::unwrapped(desc, node)) {
        Node::Array { item, .. } => (3, *item),
        Node::Seq { item, .. } => (2, *item),
        Node::Record(..) => (5, 0),
        _ => (0, 0),
    };
    let items = match &v.v {
        V::List(items) => Some(items),
        _ => None,
    };
    let mut frame = [0; 2];
    loop {
        match st_k::st_visit(
            &mut frame,
            kind,
            items.map_or(0, |v| v.len().try_into().unwrap()),
            items.is_some(),
        )
        .unwrap()
        {
            0 => break,
            1 => {
                let near = Near::new(0, Seeds::default());
                let mut ctx = Ctx::new(desc, Err("a tuning row has no parameters"), &near);
                let mut checked = Checked::default();
                ctx.tables = true;
                ctx.value(node, unit, v, &mut path.into(), &mut checked);
                let text = source.get(v.span.0..v.span.1);
                let raw = text.unwrap_or_default().as_bytes();
                let mut buf = vec![0; (raw.len() + 8).max(2 * checked.bytes.len())];
                let n = st_k::st_canonical(&checked.bytes, raw, ctx.faults.is_empty(), &mut buf)
                    .unwrap();
                buf.truncate(n.try_into().unwrap());
                let mut dst = vec![
                    0;
                    128 + 6
                        * (2 * path.len()
                            + id.1.len()
                            + id.2.len()
                            + file.len()
                            + raw.len()
                            + buf.len())
                ];
                let len = st_k::st_projection(
                    path.as_bytes(),
                    id.0,
                    id.1.as_bytes(),
                    id.2.as_bytes(),
                    file.as_bytes(),
                    raw,
                    &buf,
                    text.is_some(),
                    out.is_empty(),
                    false,
                    &mut dst,
                )
                .unwrap();
                out.extend_from_slice(&dst[..usize::try_from(len).unwrap()]);
            }
            2 => crate::describe::members(desc, node, Some(v), source, |m, text, _| {
                if let Some((s, child)) =
                    text.and_then(|s| crate::parse::parsed_value(s).map(|v| (s, v)))
                {
                    visit(
                        desc,
                        m.node,
                        &m.unit,
                        &child,
                        &subpath(path, &m.name, -1),
                        id,
                        file,
                        s,
                        out,
                    )
                }
            }),
            3 => {
                let i = frame[1] as usize;
                visit(
                    desc,
                    item,
                    unit,
                    &items.unwrap()[i],
                    &subpath(path, "", i as i64),
                    id,
                    file,
                    source,
                    out,
                )
            }
            _ => unreachable!(),
        }
    }
}

fn word(dst: &mut Vec<u8>, x: usize) {
    dst.extend((x as u64).to_le_bytes())
}
fn field(dst: &mut Vec<u8>, x: &[u8]) {
    word(dst, x.len());
    dst.extend_from_slice(x)
}
fn project(dst: &mut Vec<u8>, ty: &str, key: &str, v: &Checked) {
    field(dst, ty.as_bytes());
    field(dst, key.as_bytes());
    field(dst, &v.bytes);
    word(dst, v.holes.len());
    for h in &v.holes {
        use crate::Hole;
        let path = match h {
            Hole::Ref { path, to } => {
                dst.push(u8::from(to.is_some()));
                field(dst, to.as_deref().unwrap_or_default().as_bytes());
                path
            }
            Hole::Param { path, tag } => {
                dst.push(2);
                dst.extend(tag.to_le_bytes());
                path
            }
        };
        word(dst, path.len());
        for i in path {
            dst.extend(i.to_le_bytes())
        }
    }
    word(dst, v.offsets.len());
    for x in &v.offsets {
        dst.extend(x.to_le_bytes())
    }
    word(dst, v.fields.len());
    for f in &v.fields {
        for x in [f.tag, f.bytes.0, f.bytes.1, f.holes.0, f.holes.1] {
            dst.extend(x.to_le_bytes())
        }
    }
}
pub(crate) fn same(desc: &Desc, before: &[(String, String)], after: &[(String, String)]) -> bool {
    let mut data = [vec![], vec![]];
    let valid = scan(desc, [before, after], true, &mut data);
    st_k::st_same(&data[0], &data[1], valid, valid).unwrap()
}
