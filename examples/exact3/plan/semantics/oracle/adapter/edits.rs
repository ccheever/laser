use super::*;
use plan_semantics_k::ffi as k;
include!("projection.rs");
include!("ranges.rs");

fn text(p: &Plan) -> Vec<u8> {
    let mut v = Vec::new();
    for s in p.strings.iter() {
        v.extend((u32::try_from(s.len()).unwrap()).to_le_bytes());
        v.extend(s.as_bytes());
    }
    v
}
fn words(p: &Plan) -> (Vec<u8>, Vec<u64>) {
    let mut bytes = Vec::new();
    let mut spans = Vec::new();
    for s in p.strings.iter() {
        spans.push(
            u64::from(u32::try_from(bytes.len()).unwrap())
                | (u64::from(u32::try_from(s.len()).unwrap()) << 32),
        );
        bytes.extend(s.as_bytes());
    }
    (bytes, spans)
}

pub(super) fn design<'a>(p: &Plan, next: &'a Plan) -> Option<Cow<'a, Plan>> {
    let (structure, mask) = codec_k::image(p, true);
    let values: Vec<_> = mask.into_iter().map(u8::from).collect();
    let (old, left) = words(p);
    let (new, right) = words(next);
    let ids = |p: &Plan| {
        p.theme
            .iter()
            .map(|r| r.value.0)
            .chain(p.theme_slices.iter().map(|r| r.value.0))
            .collect::<Vec<_>>()
    };
    let ids0 = ids(p);
    let mut mapped = vec![0; ids0.len()];
    let mut strings = vec![u64::MAX; left.len() + ids0.len()];
    match k::plan_with_design(
        &structure,
        &codec_k::image(next, true).0,
        &p.code,
        &next.code,
        &old,
        &new,
        &values,
        &left,
        &right,
        &ids0,
        &ids(next),
        &mut strings,
        &mut mapped,
    )
    .unwrap()
    {
        0 => None,
        1 => Some(Cow::Borrowed(next)),
        2 => {
            let mut live = p.clone();
            for (i, v) in strings
                .into_iter()
                .take_while(|v| *v != u64::MAX)
                .enumerate()
            {
                if v >> 32 != 0 {
                    let s = next.str(StrId(v as u32));
                    if i < left.len() {
                        live.strings.set(i, s)
                    } else {
                        live.strings.push(s)
                    }
                }
            }
            for (field, id) in live
                .theme
                .iter_mut()
                .map(|r| &mut r.value)
                .chain(live.theme_slices.iter_mut().map(|r| &mut r.value))
                .zip(mapped)
            {
                *field = StrId(id);
            }
            Some(Cow::Owned(live))
        }
        status => panic!("design refusal {status}"),
    }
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
        dst.resize(spans.iter().map(|s| (s >> 32) as usize).sum(), 0);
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

pub(super) fn packages(p: &Plan) -> BTreeMap<&str, &str> {
    let mut ids = vec![0; p.modules.len() + p.views.len() + p.module_events.len()];
    let n = lookup(p, 10, "", &[], 0, 0, 0, &mut ids, &mut []);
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
) -> [u32; 12] {
    let mut raw = Vec::new();
    let mut ends = Vec::new();
    for s in binds {
        raw.extend(s.as_bytes());
        ends.push(u32::try_from(raw.len()).unwrap());
    }
    let mut scratch = vec![0; raw.len() + ends.len()];
    let mut output =
        vec![0; scratch.len() + name.len() + interface.0.len() + interface.1.len() + agent.len()];
    let mut r = [0; 12];
    let n = k::plan_semantics_edit(
        &sem_rows(p),
        &text(p),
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
    if op >= 3 {
        assert_eq!(r[1], 0, "invalid edit index");
    }
    r
}
pub(super) fn pages(p: &Plan, route: &RoutesRow) -> Option<Vec<String>> {
    if !k::plan_semantics_static(p.str(route.pages).as_bytes()).unwrap() {
        return None;
    }
    let bytes = p.bytes(route.pages_args);
    let mut dst = vec![0; bytes.len()];
    let mut spans = vec![0; bytes.len()];
    let n = lookup(
        p,
        9,
        p.str(route.pages),
        bytes,
        0,
        0,
        0,
        &mut spans,
        &mut dst,
    );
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
