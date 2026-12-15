extern crate self as exact_engine_cost;
include!(env!("EC_BINDINGS"));
use exact_engine_api::*;
use exact_scene::Snapshot;
use serde_json::{json, Value};
#[cfg(test)]
use std::time::Instant;
mod counter;
pub use counter::{measured, Cost};
mod drive;
use drive::*;
pub use drive::{rows_plan, rows_run, run, run_with};
#[cfg(test)]
mod resident;
#[cfg(test)]
mod tests;

pub struct Font;
fn font(text: &[u8], size: f32, width: f32, offer: u32) -> Metrics {
    let mut d = [0; 3];
    assert!(ffi::ec_font(text, size, width, offer, &mut d).unwrap());
    let [width, height, baseline] = d.map(f32::from_bits);
    Metrics {
        width,
        height,
        baseline,
    }
}
impl Platform for Font {
    fn measure(&self, text: &str, size: f32, width: f32) -> Metrics {
        font(text.as_bytes(), size, width, 0)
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
        let s: String = r.runs.iter().map(|run| run.text.as_ref()).collect();
        font(s.as_bytes(), r.runs[0].style.font_size, w, tag)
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
pub fn median(mut v: Vec<u64>) -> u64 {
    ffi::ec_median(&mut v).unwrap()
}
pub fn same(a: &Sample, b: &Sample) -> Result<(), String> {
    fn bytes(s: &Sample) -> Vec<u8> {
        let mut v = Vec::new();
        for name in s.texts.iter().chain([&s.url]) {
            v.extend((name.len() as u64).to_le_bytes());
            v.extend(name.as_bytes());
        }
        v
    }
    message(
        ffi::ec_same(a.frames == b.frames, &bytes(a), &bytes(b)).unwrap(),
        0,
        0,
    )
}
fn pairs(s: &Sample) -> impl Iterator<Item = u64> + '_ {
    s.phases.iter().flat_map(|(_, c)| [c.instructions, c.ns])
}
impl Sample {
    pub fn cost(&self) -> Cost {
        let mut d = [0; 2];
        assert!(ffi::ec_cost(&pairs(self).collect::<Vec<_>>(), &mut d).unwrap());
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
pub fn summary(v: &[Sample]) -> Value {
    let rows: Vec<_> = v
        .iter()
        .flat_map(|s| std::iter::once(s.phases.len() as u64).chain(pairs(s)))
        .collect();
    let first = &v[0];
    let mut d = vec![0; 3 * (first.phases.len() + 1)];
    assert!(ffi::ec_summary(&rows, &mut vec![0; v.len()], &mut d).unwrap());
    let phases:Vec<_>=first.phases.iter().zip(d[3..].chunks_exact(3)).map(|((name,_),r)|json!({"name":name,"instructions":r[0],"wall_ns_median":r[1],"wall_ns_min":r[2]})).collect();
    json!({"repetitions":v.len(),"instructions":d[0],"wall_ns_median":d[1],"wall_ns_min":d[2],"revision_bytes":first.bytes,"changed_nodes":first.changed,"revisions":first.revisions,"reads":first.reads,"writes":first.writes,"read_names":first.read_names,"write_names":first.write_names,"phases":phases,"publication_changed_nodes":first.publications})
}
