extern crate self as exact_engine_cost;
include!(env!("EC_BINDINGS"));
use exact_engine_api::*;
use exact_scene::Snapshot;
#[cfg(test)]
use serde_json::json;
use serde_json::Value;
#[cfg(test)]
use std::time::Instant;
mod counter;
pub use counter::{measured, Cost};
mod drive;
#[cfg(test)]
use drive::*;
pub use drive::{rows_plan, rows_run, run, run_with};
#[cfg(test)]
mod resident;
#[cfg(test)]
mod tests;

pub struct Font;
// The observer checks this convention against the target's actual Rust min.
const WIDTH_ON_TIE: bool = cfg!(target_arch = "x86_64");
fn metrics(d: [u32; 3]) -> Metrics {
    let [width, height, baseline] = d.map(f32::from_bits);
    Metrics {
        width,
        height,
        baseline,
    }
}
// Transport limit only. Even a single str can be longer than one ABI
// slice. End each loan on a scalar boundary and retain empty first runs.
const WINDOW: usize = 1 << 20;
pub(crate) fn text_parts<'a>(
    runs: impl Iterator<Item = (&'a str, f32)>,
    width: f32,
    offer: u32,
    limit: usize,
) -> Metrics {
    let mut first = true;
    let mut state = [0; 3];
    for (mut text, size) in runs {
        loop {
            let n = text.floor_char_boundary(limit);
            let (part, rest) = text.split_at(n);
            assert!(ffi::ec_text_part(part.as_bytes(), size, first, &mut state).unwrap());
            first = false;
            if rest.is_empty() {
                break;
            }
            text = rest;
        }
    }
    let mut d = [0; 3];
    assert!(ffi::ec_text_done(&state, width, offer, WIDTH_ON_TIE, &mut d).unwrap());
    metrics(d)
}
impl Platform for Font {
    fn measure(&self, text: &str, size: f32, width: f32) -> Metrics {
        if text.len() > WINDOW {
            return text_parts(std::iter::once((text, size)), width, 0, WINDOW);
        }
        let mut d = [0; 3];
        assert!(ffi::ec_plain(text.as_bytes(), size, width, WIDTH_ON_TIE, &mut d).unwrap());
        metrics(d)
    }
}
impl exact_scene::text::StyledPlatform for Font {
    fn measure(&self, r: &exact_scene::text::Measurement<'_>) -> Metrics {
        use exact_scene::text::AxisOffer::*;
        let (tag, w) = match r.width {
            Definite(w) => (0, w),
            MinContent => (1, 0.),
            MaxContent => (2, 0.),
        };
        let mut runs = Vec::new();
        for run in r.runs {
            if runs.len() + 8 + run.text.len() > WINDOW {
                return text_parts(
                    r.runs.iter().map(|t| (t.text.as_ref(), t.style.font_size)),
                    w,
                    tag,
                    WINDOW,
                );
            }
            runs.extend(run.style.font_size.to_le_bytes());
            runs.extend(u32::try_from(run.text.len()).unwrap().to_le_bytes());
            runs.extend(run.text.as_bytes());
        }
        let mut d = [0; 3];
        assert!(ffi::ec_styled(&runs, w, tag, WIDTH_ON_TIE, &mut d).unwrap());
        metrics(d)
    }
}

fn message(code: u32, a: u64, b: u64) -> Result<(), String> {
    if code == 0 {
        return Ok(());
    }
    let mut buf = [0; 1024];
    let n = ffi::ec_error(code, a, b, &mut buf).unwrap();
    Err(std::str::from_utf8(&buf[..n as usize]).unwrap().to_owned())
}
pub fn ceiling(count: u64, limit: u64) -> Result<(), String> {
    message(ffi::ec_ceiling(count, limit).unwrap(), count, limit)
}
pub fn calibration(empty: u64, a: u64, b: u64) -> Result<(), String> {
    message(ffi::ec_calibration(empty, a, b).unwrap(), 0, 0)
}
pub fn law(ratio: f64, bound: f64, awaited: Option<f64>) -> Result<(), String> {
    let other = awaited.unwrap_or(bound);
    message(
        ffi::ec_law(ratio, bound, awaited.is_some(), other).unwrap(),
        ratio.to_bits(),
        other.to_bits(),
    )
}
pub(crate) fn median_parts(values: &[u64], limit: usize) -> u64 {
    let mut state = [0; 260];
    let mut first = true;
    loop {
        for xs in values.chunks(limit) {
            match ffi::ec_select_part(xs, values.len() as u64, first, &mut state).unwrap() {
                0 => return state[0],
                1 => first = false,
                _ => unreachable!(),
            }
        }
    }
}
pub fn median(mut v: Vec<u64>) -> u64 {
    if v.len() > WINDOW {
        return median_parts(&v, WINDOW);
    }
    ffi::ec_median(&mut v).unwrap()
}
pub fn same(a: &Sample, b: &Sample) -> Result<(), String> {
    // Compare lengths in K before lending paired parts. Never pack a
    // whole column into a single length-limited ABI argument.
    fn lengths(a: usize, b: usize) -> Result<(), String> {
        message(
            ffi::ec_same(true, &a.to_le_bytes(), &b.to_le_bytes()).unwrap(),
            0,
            0,
        )
    }
    fn strings(a: &str, b: &str) -> Result<(), String> {
        lengths(a.len(), b.len())?;
        for (x, y) in a.as_bytes().chunks(WINDOW).zip(b.as_bytes().chunks(WINDOW)) {
            message(ffi::ec_same(true, x, y).unwrap(), 0, 0)?;
        }
        Ok(())
    }
    lengths(a.frames.len(), b.frames.len())?;
    for (left, right) in a.frames.chunks(WINDOW).zip(b.frames.chunks(WINDOW)) {
        let n = left.len() as u32;
        let m = right.len() as u32;
        let mut status = ffi::ec_frame(n, m, 0, true, b"", b"").unwrap();
        for (i, ((ta, ua), (tb, ub))) in left.iter().zip(right).enumerate() {
            if status != 1 {
                break;
            }
            status = ffi::ec_frame(n, m, i as u32 + 1, ta == tb, b"", b"").unwrap();
            if status != 2 {
                strings(ua, ub)?;
            }
        }
        message(ffi::ec_same(status == 0, b"", b"").unwrap(), 0, 0)?;
    }
    lengths(a.texts.len(), b.texts.len())?;
    for (left, right) in a.texts.iter().zip(&b.texts) {
        strings(left, right)?;
    }
    strings(&a.url, &b.url)
}
fn pairs(s: &Sample) -> impl Iterator<Item = u64> + '_ {
    s.phases.iter().flat_map(|(_, c)| [c.instructions, c.ns])
}
impl Sample {
    pub fn cost(&self) -> Cost {
        let mut d = [0; 2];
        let mut pairs = Vec::new();
        for (_, c) in &self.phases {
            pairs.extend([c.instructions, c.ns]);
            if pairs.len() == WINDOW {
                assert!(ffi::ec_cost(&pairs, &mut d).unwrap());
                pairs.clear();
                pairs.extend(d);
            }
        }
        assert!(ffi::ec_cost(&pairs, &mut d).unwrap());
        Cost {
            instructions: d[0],
            ns: d[1],
        }
    }
    fn phase<T>(&mut self, label: &str, f: impl FnOnce() -> T) -> T {
        let (v, c) = measured(f);
        self.phases.push((label.into(), c));
        v
    }
}
// K returns fully decoded constructors in preorder. Rust supplies only
// the public serde_json representation, without a JSON reader or schema.
fn materialize(nodes: &mut std::slice::Iter<'_, ffi::EcValue>, text: &[u8]) -> Value {
    let node = nodes.next().unwrap();
    let string = |v: &ffi::EcValue| {
        let start = v.offset as usize;
        std::str::from_utf8(&text[start..start + v.value as usize])
            .unwrap()
            .to_owned()
    };
    match node.kind {
        1 => Value::Array((0..node.value).map(|_| materialize(nodes, text)).collect()),
        3 => Value::Object(
            (0..node.value)
                .map(|_| {
                    let key = nodes.next().unwrap();
                    assert_eq!(key.kind, 5);
                    (string(key), materialize(nodes, text))
                })
                .collect(),
        ),
        6 => Value::String(string(node)),
        9 => node.value.into(),
        _ => unreachable!(),
    }
}

pub fn summary(v: &[Sample]) -> Value {
    let rows: Vec<_> = v
        .iter()
        .flat_map(|s| std::iter::once(s.phases.len() as u64).chain(pairs(s)))
        .collect();
    let first = &v[0];
    let mut d = vec![0; 3 * (first.phases.len() + 1)];
    let mut names = Vec::new();
    for name in first
        .phases
        .iter()
        .map(|p| &p.0)
        .chain(&first.read_names)
        .chain(&first.write_names)
    {
        names.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        names.extend(name.as_bytes());
    }
    let meta = [
        v.len(),
        first.revisions,
        first.changed,
        first.bytes,
        first.reads,
        first.writes,
        first.read_names.len(),
        first.write_names.len(),
    ]
    .map(|v| v as u64);
    let pubs: Vec<_> = first.publications.iter().map(|&v| v as u64).collect();
    let mut buf = vec![0; 512 + d.len() * 64 + names.len() * 6 + pubs.len() * 24];
    let mut text = vec![0; buf.len()];
    let mut nodes = vec![
        ffi::EcValue::default();
        27 + 9 * first.phases.len()
            + first.read_names.len()
            + first.write_names.len()
            + pubs.len()
    ];
    let count = ffi::ec_values_report(
        &rows,
        &meta,
        &pubs,
        &names,
        &mut vec![0; v.len()],
        &mut d,
        &mut buf,
        &mut text,
        &mut nodes,
    )
    .unwrap();
    assert!(count != u32::MAX);
    let mut it = nodes[..count as usize].iter();
    let result = materialize(&mut it, &text);
    assert!(it.next().is_none());
    result
}
