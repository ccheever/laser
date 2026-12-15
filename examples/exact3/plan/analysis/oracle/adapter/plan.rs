use exact_plan::*;

// A projection of row columns, without analysis or resolution. Each
// directory slot points at a count followed by fixed-width rows.
fn word(b: &mut Vec<u8>, n: u32) {
    b.extend(n.to_le_bytes())
}
fn count(n: usize) -> u32 {
    n.try_into().expect("portable plan size")
}
fn table(b: &mut Vec<u8>, slot: usize, n: usize) {
    let off = count(b.len()).to_le_bytes();
    b[4 * slot..4 * slot + 4].copy_from_slice(&off);
    word(b, count(n))
}
fn rows<const N: usize>(b: &mut Vec<u8>, slot: usize, it: impl ExactSizeIterator<Item = [u32; N]>) {
    table(b, slot, it.len());
    for r in it {
        for x in r {
            word(b, x)
        }
    }
}
pub fn resource(b: &mut Vec<u8>, r: &ResourcesRow) {
    for x in [
        r.source.0,
        r.ty.0,
        r.args.start,
        r.args.len,
        r.placeholder.map_or(!0, |x| x.0),
        r.placeholder_value.offset,
        r.placeholder_value.len,
    ] {
        word(b, x)
    }
}
pub fn pack(p: &Plan, id: u32) -> Vec<u8> {
    selected(p, id, &[], &[])
}
pub fn selected(p: &Plan, id: u32, codes: &[Code], handlers: &[HandlersId]) -> Vec<u8> {
    let mut b = vec![0; 96];
    b[..4].copy_from_slice(&p.router.map_or(!0, |v| v.0).to_le_bytes());
    b[92..96].copy_from_slice(&id.to_le_bytes());
    table(&mut b, 1, p.strings.iter().len());
    for s in p.strings.iter() {
        super::put(&mut b, s)
    }
    rows(
        &mut b,
        2,
        p.types.iter().map(|r| {
            [
                r.kind as u32,
                r.elem.map_or(!0, |x| x.0),
                r.fields.start,
                r.fields.len,
                r.name.0,
            ]
        }),
    );
    rows(&mut b, 3, p.fields.iter().map(|r| [r.name.0, r.ty.0]));
    table(&mut b, 4, p.resources.len());
    for r in &p.resources {
        resource(&mut b, r)
    }
    rows(
        &mut b,
        5,
        p.args.iter().map(|r| [r.expr.offset, r.expr.len]),
    );
    rows(
        &mut b,
        6,
        p.derives
            .iter()
            .map(|r| [r.body.offset, r.body.len, r.unsettled as u32]),
    );
    rows(
        &mut b,
        7,
        p.actions
            .iter()
            .map(|r| [r.body.offset, r.body.len, r.writes.start, r.writes.len]),
    );
    rows(
        &mut b,
        8,
        p.handlers
            .iter()
            .map(|r| [r.event as u32, r.action.0, r.args.start, r.args.len]),
    );
    rows(&mut b, 9, p.writes.iter().map(|r| [r.slot.0]));
    rows(
        &mut b,
        10,
        p.nodes.iter().map(|r| {
            [
                r.parent.map_or(!0, |x| x.0),
                r.arm.map_or(!0, |x| x.0),
                r.bindings.start,
                r.bindings.len,
                r.handlers.start,
                r.handlers.len,
                r.surface.map_or(!0, |x| x.0),
            ]
        }),
    );
    rows(
        &mut b,
        11,
        p.bindings.iter().map(|r| [r.expr.offset, r.expr.len]),
    );
    rows(
        &mut b,
        12,
        p.regions.iter().map(|r| {
            [
                r.parent.map_or(!0, |x| x.0),
                r.arm.map_or(!0, |x| x.0),
                r.kind as u32,
                r.subject.offset,
                r.subject.len,
                r.key.offset,
                r.key.len,
                r.arms.start,
                r.arms.len,
            ]
        }),
    );
    rows(&mut b, 13, p.arms.iter().map(|r| [r.region.0]));
    rows(
        &mut b,
        14,
        p.surfaces.iter().map(|r| [r.args.start, r.args.len]),
    );
    rows(
        &mut b,
        15,
        p.surface_args.iter().map(|r| [r.expr.offset, r.expr.len]),
    );
    rows(&mut b, 16, p.tools.iter().map(|r| [r.action.0]));
    table(&mut b, 17, p.code.len());
    b.extend(p.code.iter());
    table(&mut b, 18, p.data.len());
    b.extend(p.data.iter());
    rows(&mut b, 19, codes.iter().map(|r| [r.offset, r.len]));
    rows(&mut b, 20, handlers.iter().map(|r| [r.0]));
    rows(&mut b, 21, p.list_maxima.iter().map(|r| [r.maximum]));
    let size = count(b.len());
    b[88..92].copy_from_slice(&size.to_le_bytes());
    b
}
pub fn placeholder(p: &Plan, r: &ResourcesRow, vs: &[Option<Value>], flag: bool) -> Vec<u8> {
    let mut b = pack(p, 0);
    resource(&mut b, r);
    b.push(flag as u8);
    word(&mut b, count(vs.len()));
    for v in vs {
        let x = v.as_ref().map(Value::to_bytes).unwrap_or_default();
        word(&mut b, count(x.len()));
        b.extend(x)
    }
    b
}
