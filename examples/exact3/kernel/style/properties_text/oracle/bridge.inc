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
    let mut packed = d
        .spans
        .iter()
        .map(|v| v.range.start as u64 | ((v.range.end as u64) << 32))
        .collect::<Vec<_>>();
    let mut ids = vec![0; packed.len()];
    let result = k::ks_decorations_reconcile(d.value.as_bytes(), s.as_bytes(), &mut packed, &mut ids).unwrap();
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
    let span = k::ks_control_limit_text(s.as_bytes(), n as u64).unwrap();
    &s[span.first as usize..][..span.count as usize]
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

type Payload = (PropId, exact_kernel_style::PropValue);

#[derive(Clone, Default)]
pub struct Properties {
    keys: Vec<u32>,
    slots: Vec<u32>,
    pool: Vec<Option<Payload>>,
    count: u32,
}

impl Properties {
    pub const fn new() -> Self {
        Self { keys: Vec::new(), slots: Vec::new(), pool: Vec::new(), count: 0 }
    }
    pub fn position(&self, id: PropId) -> Result<usize, usize> {
        position(&self.keys[..self.count as usize], id as u32)
    }
    pub fn at(&self, i: usize) -> &Payload {
        let v = k::ks_pt_entry(&self.keys, &self.slots, self.count, i as u32).unwrap();
        let data = self.pool[v.value as usize].as_ref().unwrap();
        assert_eq!(v.id, data.0 as u32);
        data
    }
    pub fn iter(&self) -> impl Iterator<Item = &Payload> {
        (0..self.len()).map(|i| self.at(i))
    }
    pub fn len(&self) -> usize {
        k::ks_pt_prefix(self.count, false).unwrap() as u32 as usize
    }
    pub fn is_empty(&self) -> bool {
        k::ks_pt_prefix(self.count, false).unwrap() >> 32 != 0
    }
    pub fn clear(&mut self) {
        self.count = k::ks_pt_prefix(self.count, true).unwrap() as u32;
        self.pool.truncate(self.count as usize);
    }
}
impl PartialEq for Properties {
    fn eq(&self, rhs: &Self) -> bool { self.iter().eq(rhs.iter()) }
}
impl std::fmt::Debug for Properties {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

pub fn update(
    data: &mut Properties,
    id: PropId,
    value: Option<exact_kernel_style::PropValue>,
) -> Option<exact_kernel_style::PropValue> {
    let n = data.pool.len();
    if data.slots.len() == n && value.is_some() {
        data.keys.push(0);
        data.slots.push(0);
    }
    let change = k::ks_pt_pool_write(&mut data.keys, &mut data.slots, data.count,
        n as u32, id as u32, value.is_some()).unwrap();
    assert_ne!(change, u64::MAX);
    data.count = (change >> 32) as u32;
    let slot = change as u32;
    if slot == u32::MAX { return None }
    if slot as usize == n { data.pool.push(None) }
    std::mem::replace(&mut data.pool[slot as usize], value.map(|v| (id, v))).map(|(_, v)| v)
}
