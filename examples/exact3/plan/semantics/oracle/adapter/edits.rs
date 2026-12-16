use super::*;
use plan_semantics_k::ffi as k;
include!("projection.rs");
include!("ranges.rs");

fn append_text(p: &Plan, v: &mut Vec<u8>) {
    for s in p.strings.iter() {
        v.extend((u32::try_from(s.len()).unwrap()).to_le_bytes());
        v.extend(s.as_bytes());
    }
}
fn text(p: &Plan) -> Vec<u8> {
    let mut v = Vec::new();
    append_text(p, &mut v);
    v
}
fn projected(p: &Plan) -> (Vec<u8>, u32) {
    let mut v = sem_rows(p);
    let split = u32::try_from(v.len()).unwrap();
    append_text(p, &mut v);
    (v, split)
}
pub(super) fn data(p: &mut Plan, sources: &[ResourceSource], all: bool) {
    let spans = byte_ranges(p);
    let kinds = sources
        .iter()
        .map(|s| match s {
            ResourceSource::Ordinary => 0,
            ResourceSource::Runner => 1,
            ResourceSource::Account => 2,
            ResourceSource::CredentialedFetch => 3,
            ResourceSource::AccountDependent { .. } => 4,
        })
        .collect::<Vec<u8>>();
    let mut dst = vec![0; p.data.len()];
    let mut offsets = vec![0; spans.len()];
    let run = |output: &mut [u8], offsets: &mut [u64]| {
        k::plan_semantics_data(
            &p.data,
            &spans,
            &kinds,
            u32::try_from(p.resources.len()).unwrap(),
            all,
            output,
            offsets,
        )
        .unwrap()
    };
    let mut n = run(&mut dst, &mut offsets);
    if n >> 32 == 1 {
        return;
    }
    if n >> 32 == 36 {
        dst.resize(n as u32 as usize, 0);
        n = run(&mut dst, &mut offsets);
    }
    assert_eq!(n >> 32, 0);
    for (b, v) in resource_ranges(p).zip(offsets) {
        *b = Bytes {
            offset: v as u32,
            len: (v >> 32) as u32,
        };
    }
    dst.truncate(n as usize);
    p.data = Cow::Owned(dst);
}

pub(super) fn lookup(
    p: &Plan,
    op: u32,
    name: &str,
    other: &[u8],
    start: u32,
    len: u32,
    event: u32,
    result: &mut [u64],
    output: &mut [u8],
) -> u32 {
    k::plan_semantics_lookup(
        &sem_rows(p),
        &text(p),
        name.as_bytes(),
        other,
        op,
        start,
        len,
        event,
        result,
        output,
    )
    .unwrap()
}

pub(super) fn named(p: &Plan, op: u32, name: &str) -> usize {
    lookup(p, op, name, &[], 0, 0, 0, &mut [], &mut []) as usize
}

pub(super) fn view(p: &Plan, tag: &str) -> usize {
    let (data, split) = projected(p);
    k::plan_semantics_catalog(&data, split, tag.as_bytes(), false, &mut []).unwrap() as usize
}

pub(super) fn packages(p: &Plan) -> BTreeMap<&str, &str> {
    let mut ids = vec![0; p.modules.len() + p.views.len() + p.module_events.len()];
    let (data, split) = projected(p);
    let n = k::plan_semantics_catalog(&data, split, &[], true, &mut ids).unwrap();
    ids[..n as usize]
        .iter()
        .map(|v| (p.str(StrId(*v as u32)), p.str(StrId((v >> 32) as u32))))
        .collect()
}

pub(super) fn edit(
    p: &mut Plan,
    op: u32,
    i: u64,
    name: &str,
    interface: (&str, &str),
    binds: &[&str],
    agent: &str,
) {
    let mut raw = Vec::new();
    let mut ends = Vec::new();
    for s in binds {
        raw.extend(s.as_bytes());
        ends.push(u32::try_from(raw.len()).unwrap());
    }
    let mut scratch = vec![0; raw.len() + ends.len()];
    let mut output =
        vec![0; scratch.len() + name.len() + interface.0.len() + interface.1.len() + agent.len()];
    let mut r = [0; 14];
    let (data, split) = projected(p);
    let n = k::plan_semantics_apply(
        &data,
        split,
        name.as_bytes(),
        interface.0.as_bytes(),
        interface.1.as_bytes(),
        &raw,
        agent.as_bytes(),
        &ends,
        op,
        i,
        &mut scratch,
        &mut output,
        &mut r,
    )
    .unwrap();
    assert!(n <= 5);
    for pair in r[6..=6 + n as usize].windows(2) {
        p.strings
            .push(core::str::from_utf8(&output[pair[0] as usize..pair[1] as usize]).unwrap());
    }
    // Only the Rust representation is written here. The K result
    // supplies the operation, index, row fields and suffix boundaries.
    let at = r[13] as usize;
    match r[12] {
        0 => panic!("invalid edit index"),
        1 => {
            assert_eq!(p.hatches.len(), at);
            p.hatches.push(HatchesRow {
                word: StrId(r[0]),
                platforms: u16::try_from(r[1]).unwrap(),
            });
        }
        2 => {
            assert_eq!(p.views.len(), at);
            p.views.push(ViewsRow {
                tag: StrId(r[0]),
                extension: StrId(r[1]),
                package: StrId(r[2]),
                displayed: r[3] != 0,
                binds: StrId(r[4]),
                agent: StrId(r[5]),
            });
        }
        3 => p.modules[at].substitute = StrId(r[0]),
        4 => p.tools[at].face = StrId(r[0]),
        _ => unreachable!(),
    }
}
pub(super) fn pages(p: &Plan, route: &RoutesRow) -> Option<Vec<String>> {
    let cap = p.data.len().min(route.pages_args.len as usize);
    let mut dst = vec![0; cap];
    let mut spans = vec![0; cap];
    let n = lookup(
        p,
        11,
        p.str(route.pages),
        &p.data,
        route.pages_args.offset,
        route.pages_args.len,
        0,
        &mut spans,
        &mut dst,
    );
    assert_ne!(n, u32::MAX - 1, "invalid page range");
    if n == u32::MAX {
        return None;
    }
    Some(
        spans[..n as usize]
            .iter()
            .map(|v| {
                let start = *v as u32 as usize;
                String::from_utf8(dst[start..start + (v >> 32) as usize].to_vec()).unwrap()
            })
            .collect(),
    )
}
