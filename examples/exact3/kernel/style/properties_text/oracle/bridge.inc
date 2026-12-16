use exact_kernel_style::{
    control::{Progress, Range},
    decorations::{Decorations, Edit, Range as Span, Resolved},
    mono_text::{AxisOffer, Monospace, Paragraph, TextMetrics, TextRun},
    PropId, PropList,
};
use laser_style as k;

pub fn position(ids: &[u32], id: u32) -> Result<usize, usize> {
    let index = k::ks_pt_position(ids, id).unwrap();
    let n = index as u32 as usize;
    if index >> 32 != 0 {
        Ok(n)
    } else {
        Err(n)
    }
}
pub fn bounds(v: u64) -> Option<Span> {
    (v != 0).then_some(Span {
        start: v as u32,
        end: (v >> 32) as u32,
    })
}
pub fn edit(before: &str, after: &str) -> [u32; 6] {
    let mut v = [0; 6];
    assert!(k::ks_pt_edit(before.as_bytes(), after.as_bytes(), &mut v).unwrap());
    v
}
pub fn between(before: &str, after: &str) -> Edit {
    let v = edit(before, after);
    Edit {
        start: v[0],
        old_end: v[1],
        new_end: v[2],
    }
}
pub fn resolve(d: &Decorations, s: &str) -> Resolved {
    let change = edit(&d.value, s);
    let mut packed = d
        .spans
        .iter()
        .map(|v| v.range.start as u64 | ((v.range.end as u64) << 32))
        .collect::<Vec<_>>();
    let mut ids = vec![0; packed.len()];
    let result = k::ks_decorations_resolve(&change, &mut packed, &mut ids).unwrap();
    assert!(result.provisional <= 1);
    let mut spans = Vec::with_capacity(result.count as usize);
    for i in result.first..result.first + result.count {
        let i = i as usize;
        let src = d.spans[ids[i] as usize].name.as_bytes();
        let mut name = vec![0; src.len()];
        assert!(k::ks_pt_copy_text(src, &mut name).unwrap());
        spans.push(exact_kernel_style::decorations::Span {
            name: String::from_utf8(name).unwrap(),
            range: bounds(packed[i]).unwrap(),
        });
    }
    Resolved {
        provisional: result.provisional != 0,
        spans,
    }
}
pub fn label(s: &str) -> String {
    let mut buf = vec![0; s.len()];
    let n = k::ks_control_option_label(s.as_bytes(), &mut buf).unwrap() as usize;
    buf.truncate(n);
    String::from_utf8(buf).unwrap()
}
pub fn field(props: &PropList, id: PropId) -> &[u8] {
    props.str(id).unwrap_or_default().as_bytes()
}
pub fn range(p: &PropList) -> Range {
    let v = k::ks_range_of(
        field(p, PropId::Min),
        field(p, PropId::Max),
        field(p, PropId::Step),
        cfg!(target_arch = "aarch64"),
    )
    .unwrap();
    assert!(v.hasStep <= 1);
    Range {
        min: f64::from_bits(v.minBits),
        max: f64::from_bits(v.maxBits),
        step: (v.hasStep != 0).then_some(f64::from_bits(v.stepBits)),
    }
}
pub fn sanitize(r: &Range, v: f64, shown: Option<&[u8]>) -> f64 {
    let mut dst = [0.];
    if !k::ks_pt_sanitize(
        r.min,
        r.max,
        r.step.unwrap_or_default(),
        r.step.is_some(),
        v,
        shown.is_some(),
        shown.unwrap_or_default(),
        &mut dst,
    )
    .unwrap()
    {
        panic!(
            "min > max, or either was NaN. min = {:?}, max = {:?}",
            r.min, r.max
        )
    }
    dst[0]
}
pub fn progress(p: &PropList) -> Progress {
    let v = k::ks_progress_of(field(p, PropId::Value), field(p, PropId::Max)).unwrap();
    Progress {
        value: f64::from_bits(v.valueBits),
        max: f64::from_bits(v.maxBits),
    }
}
pub fn maxlength(p: &PropList) -> Option<usize> {
    let n = p
        .get(PropId::Maxlength)
        .and_then(|v| v.as_int())
        .unwrap_or(-1);
    usize::try_from(
        k::ks_control_text_maxlength(
            field(p, PropId::SemanticTag),
            field(p, PropId::Type),
            p.str(PropId::Type).is_some(),
            n,
            usize::MAX as u64,
        )
        .unwrap(),
    )
    .ok()
}
pub fn limit<'a>(p: &PropList, s: &'a str) -> &'a str {
    let n = maxlength(p).unwrap_or(usize::MAX);
    &s[..k::ks_pt_limit(s.as_bytes(), n as u64).unwrap() as usize]
}
include!("pt_pack.inc");
pub fn measure(
    m: &Monospace,
    runs: &[TextRun<'_>],
    p: &Paragraph,
    width: AxisOffer,
) -> TextMetrics {
    let (packed, s, mut data) = pack_fields(false, m, runs, p, width);
    assert!(k::ks_pt_run_offsets(s.as_bytes(), &mut data).unwrap());
    let mut meta = [0; 14];
    meta[..13].copy_from_slice(&packed);
    meta[13] = cfg!(target_arch = "aarch64") as u32;
    let mut mask = vec![0; s.len()];
    let mut word = vec![0.; s.len()];
    let mut dst = [0.; 3];
    match k::ks_pt_measure(s.as_bytes(), &meta, &data, &mut mask, &mut word, &mut dst).unwrap() {
        0 => TextMetrics::default(),
        1 => TextMetrics {
            width: dst[0],
            height: dst[1],
            first_baseline: Some(dst[2]),
            pending: false,
        },
        _ => panic!("invalid text run layout"),
    }
}

pub fn update(
    entries: &mut Vec<(PropId, exact_kernel_style::PropValue)>,
    id: PropId,
    value: Option<exact_kernel_style::PropValue>,
) -> Option<exact_kernel_style::PropValue> {
    const N: usize = PropId::ALL.len();
    let mut keys = [0u32; N];
    let mut handles = [0u32; N];
    let n = entries.len();
    for (i, (prop, _)) in entries.iter().enumerate() {
        keys[i] = *prop as u32;
        handles[i] = i as u32;
    }
    let input = value.as_ref().map_or(u32::MAX, |_| n as u32);
    let result = k::ks_pt_update(&mut keys, &mut handles, n as u32, id as u32, input).unwrap();
    assert_ne!(result, u64::MAX);
    let next = (result >> 32) as usize;
    let mut payloads: [Option<(PropId, exact_kernel_style::PropValue)>; N + 1] =
        [const { None }; N + 1];
    for (slot, v) in payloads.iter_mut().zip(entries.drain(..)) {
        *slot = Some(v);
    }
    payloads[n] = value.map(|v| (id, v));
    entries.reserve_exact(next);
    for i in 0..next {
        let entry = payloads[handles[i] as usize].take().unwrap();
        assert_eq!(entry.0 as u32, keys[i]);
        entries.push(entry);
    }
    payloads
        .get_mut(result as u32 as usize)
        .and_then(Option::take)
        .map(|(_, v)| v)
}
