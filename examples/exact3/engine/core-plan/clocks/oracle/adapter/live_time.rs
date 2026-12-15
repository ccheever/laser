use crate::{clock_abi as k, vocab::PropId};
use exact_core::{CoreFault, SlotId, TimeWrite, Turn};

pub(crate) fn instant(n: f64) -> bool {
    k::cp_clocks_instant(n).unwrap()
}

#[cfg(test)]
#[derive(Clone, Copy)]
#[allow(dead_code)]
struct TimeRequest<'a> {
    datetime: f64,
    now: f64,
    format: &'a str,
    locale: &'a str,
    time_zone: &'a str,
    utc_offset: f64,
}

#[cfg(test)]
fn english(r: &TimeRequest<'_>) -> Option<String> {
    let mut dst = [0; 64];
    let n = k::cp_clocks_format_into(
        &mut dst,
        r.datetime,
        r.now,
        r.utc_offset,
        r.format.as_bytes(),
        false,
    )
    .unwrap();
    (n != 0).then(|| String::from_utf8(dst[..n as usize].to_vec()).unwrap())
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimeContext {
    pub epoch_at_zero: f64,
    pub utc_offset: f64,
    pub locale: String,
    pub time_zone: String,
}

fn context(
    defaults: bool,
    epoch: f64,
    offset: f64,
    locale: &str,
    zone: &str,
) -> ([u64; 4], Vec<u8>) {
    let mut bytes = vec![0; 9.max(locale.len() + 1 + zone.len())];
    let mut meta = [0; 4];
    assert_eq!(
        k::cp_time_context(
            defaults,
            epoch.to_bits(),
            offset.to_bits(),
            locale.as_bytes(),
            zone.as_bytes(),
            &mut meta,
            &mut bytes
        ),
        Ok(0)
    );
    bytes.truncate(meta[3] as usize);
    (meta, bytes)
}

impl Default for TimeContext {
    fn default() -> Self {
        Self::decode(context(true, 0., 0., "", ""))
    }
}

impl TimeContext {
    fn decode((m, b): ([u64; 4], Vec<u8>)) -> Self {
        let at = m[2] as usize;
        Self {
            epoch_at_zero: f64::from_bits(m[0]),
            utc_offset: f64::from_bits(m[1]),
            locale: String::from_utf8(b[..at].to_vec()).unwrap(),
            time_zone: String::from_utf8(b[at + 1..].to_vec()).unwrap(),
        }
    }

    pub fn from_host_facts(f: &exact_core_data::host_facts::HostFacts) -> Self {
        Self::decode(context(
            false,
            f.epoch_at_zero,
            f.utc_offset,
            &f.locale,
            &f.time_zone,
        ))
    }
}

fn bits(id: SlotId) -> u64 {
    (u64::from(id.generation) << 32) | u64::from(id.slot)
}
fn slot(x: u64) -> SlotId {
    SlotId {
        slot: x as u32,
        generation: (x >> 32) as u32,
    }
}

#[derive(Clone)]
pub(crate) struct LiveTimes {
    pub(crate) context: TimeContext,
    meta: [u64; 4],
    key: Vec<u8>,
    rows: Vec<u64>,
    bytes: Vec<u8>,
}

impl Default for LiveTimes {
    fn default() -> Self {
        Self {
            context: TimeContext::default(),
            meta: [0; 4],
            key: Vec::new(),
            rows: vec![0],
            bytes: Vec::new(),
        }
    }
}

fn dispatch(status: Result<u32, k::LaserError>) -> Result<(), CoreFault> {
    match status {
        Ok(0) => Ok(()),
        Ok(1) => Err(CoreFault::AllocationRefused),
        _ => Err(CoreFault::InvalidPlan),
    }
}

impl LiveTimes {
    pub(crate) fn due(&self) -> Option<f64> {
        let mut value = [0];
        k::cp_live_times_due(&self.rows, &mut value)
            .unwrap()
            .then(|| f64::from_bits(value[0]))
    }
    pub(crate) fn has_text(&self, id: SlotId) -> bool {
        k::cp_live_times_has_text(&self.rows, bits(id)).unwrap()
    }
    pub(crate) fn stage(
        &self,
        turn: &mut Turn<'_>,
        names: &mut exact_core::scene_names::Names,
        now_ms: f64,
        ctx: &TimeContext,
    ) -> Result<(Self, bool), CoreFault> {
        let datetime = PropId::Datetime as u16;
        let format = PropId::TimeFormat as u16;
        let mut cap = self.rows[0] as usize;
        turn.for_each_time_write(datetime, format, |_, _| cap += 1);
        let mut rows = vec![0; 1 + 13 * cap];
        let mut bytes = vec![0; 320 * cap];
        let mut effects = vec![0; 1 + 6 * cap];
        dispatch(k::cp_live_times_begin(
            &self.rows,
            &self.bytes,
            &mut rows,
            &mut bytes,
        ))?;
        let mut result = Ok(());
        turn.for_each_time_write(datetime, format, |id, w| {
            if result.is_err() {
                return;
            }
            let (op, has, raw, text) = match w {
                TimeWrite::Removed => (3, false, 0, ""),
                TimeWrite::Tag(s) => (0, s.is_some(), 0, s.unwrap_or_default()),
                TimeWrite::Datetime(v) => (1, v.is_some(), v.unwrap_or_default().to_bits(), ""),
                TimeWrite::Format(s) => (2, s.is_some(), 0, s.unwrap_or_default()),
            };
            result = dispatch(k::cp_live_times_write(
                &mut rows,
                &mut bytes,
                bits(id),
                op,
                has,
                raw,
                text.as_bytes(),
            ));
        });
        result?;
        for i in (0..rows[0] as usize).rev() {
            let id = rows[1 + 13 * i];
            if !turn.is_live(slot(id)) {
                dispatch(k::cp_live_times_write(
                    &mut rows,
                    &mut bytes,
                    id,
                    3,
                    false,
                    0,
                    &[],
                ))?;
            }
        }
        let (meta, key) = context(
            false,
            ctx.epoch_at_zero,
            ctx.utc_offset,
            &ctx.locale,
            &ctx.time_zone,
        );
        let changed = k::cp_clocks_context_changed(&self.meta, &meta, &self.key, &key).unwrap();
        dispatch(k::cp_live_times_stage(
            &mut rows,
            &mut bytes,
            &mut effects,
            now_ms,
            ctx.epoch_at_zero,
            ctx.utc_offset,
            changed,
        ))?;
        for effect in effects[1..].chunks_exact(3).take(effects[0] as usize) {
            let id = slot(effect[0]);
            let i = effect[2] as usize;
            let load = |offset: usize, field: usize| {
                let start = i * 320 + offset;
                let end = start + rows[1 + i * 13 + field] as usize;
                core::str::from_utf8(&bytes[start..end]).unwrap()
            };
            for step in 0..3 {
                match k::cp_clocks_effect(effect[1], step, names.role(id).is_some()).unwrap() {
                    0 => break,
                    1 => turn.set_text_reservation(id, None)?,
                    2 => turn.set_text_reservation(id, Some(load(64, 9)))?,
                    3 => turn.text_present(id, true)?,
                    4 => turn.set_text(id, load(0, 8))?,
                    5 => names.show(id, true)?,
                    6 => turn.set_text(id, "")?,
                    7 => turn.text_present(id, false)?,
                    8 => names.show(id, false)?,
                    _ => return Err(CoreFault::InvalidPlan),
                }
            }
        }
        rows.truncate(1 + 13 * rows[0] as usize);
        bytes.truncate(320 * rows[0] as usize);
        Ok((
            Self {
                context: ctx.clone(),
                meta,
                key,
                rows,
                bytes,
            },
            effects[0] != 0,
        ))
    }
}
