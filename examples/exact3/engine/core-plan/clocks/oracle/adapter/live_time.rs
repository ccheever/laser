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
    {
        dispatch(k::cp_clocks_format_status(
            r.datetime,
            r.now,
            r.utc_offset,
            r.format.as_bytes(),
        ))
        .unwrap();
    }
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

#[derive(Clone, Debug)]
pub struct TimeContext {
    pub epoch_at_zero: f64,
    pub utc_offset: f64,
    pub locale: String,
    pub time_zone: String,
}

// Keep the owner key small. The exceptional path lends the original
// public context strings in bounded pieces with no combined allocation.
fn streamed(locale: &str, zone: &str) -> bool {
    k::cp_clocks_paged(locale.len() as u64, zone.len() as u64).unwrap()
}

fn chunks(ctx: &TimeContext) -> impl Iterator<Item = u8> + '_ {
    ctx.locale
        .bytes()
        .chain([b'/'])
        .chain(ctx.time_zone.bytes())
}

fn context(
    defaults: bool,
    epoch: f64,
    offset: f64,
    locale: &str,
    zone: &str,
) -> ([u64; 4], Vec<u8>) {
    if !defaults && streamed(locale, zone) {
        return ([epoch.to_bits(), offset.to_bits(), 0, 0], Vec::new());
    }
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

impl PartialEq for TimeContext {
    fn eq(&self, rhs: &Self) -> bool {
        for (lhs, right) in [
            (&self.locale, &rhs.locale),
            (&self.time_zone, &rhs.time_zone),
        ] {
            let mut a = lhs.as_bytes().chunks(65536);
            let mut b = right.as_bytes().chunks(65536);
            loop {
                let left = a.next().unwrap_or_default();
                let right = b.next().unwrap_or_default();
                if !k::cp_clocks_equal(
                    self.epoch_at_zero,
                    rhs.epoch_at_zero,
                    self.utc_offset,
                    rhs.utc_offset,
                    left,
                    right,
                )
                .unwrap()
                {
                    return false;
                }
                if left.is_empty() {
                    break;
                }
            }
        }
        true
    }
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
        if streamed(&f.locale, &f.time_zone) {
            return Self {
                epoch_at_zero: f.epoch_at_zero,
                utc_offset: f.utc_offset,
                locale: f.locale.clone(),
                time_zone: f.time_zone.clone(),
            };
        }
        Self::decode(context(
            false,
            f.epoch_at_zero,
            f.utc_offset,
            &f.locale,
            &f.time_zone,
        ))
    }
}

// An ordinary Rust arithmetic operation uses this crate's actual
// overflow-checks setting. K has already computed the wrapped result.
fn host_overflow(code: u32) {
    match code {
        3 => {
            let _ = core::hint::black_box(i64::MAX) + 1;
        }
        4 => {
            let _ = -core::hint::black_box(i64::MIN);
        }
        _ => (),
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
        Ok(code @ (3 | 4)) => {
            host_overflow(code);
            Ok(())
        }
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
        let mut writes = 0u64;
        turn.for_each_time_write(datetime, format, |_, _| writes += 1);
        let mut sizes = [0; 3];
        dispatch(k::cp_clocks_layout(&self.rows, writes, &mut sizes))?;
        let mut rows = vec![0; sizes[0] as usize];
        let mut bytes = vec![0; sizes[1] as usize];
        let mut effects = vec![0; sizes[2] as usize];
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
            result = dispatch(k::cp_live_times_observe(
                &mut rows,
                &mut bytes,
                bits(id),
                turn.is_live(id),
                op,
                has,
                raw,
                text.as_bytes(),
            ));
        });
        result?;
        let mut prune = [0; 3];
        let mut live = false;
        loop {
            match k::cp_clocks_prune(&mut rows, &mut bytes, &mut prune, live).unwrap() {
                0 => break,
                1 => live = turn.is_live(slot(prune[2])),
                _ => return Err(CoreFault::InvalidPlan),
            }
        }
        let (meta, key) = context(
            false,
            ctx.epoch_at_zero,
            ctx.utc_offset,
            &ctx.locale,
            &ctx.time_zone,
        );
        if streamed(&ctx.locale, &ctx.time_zone)
            || streamed(&self.context.locale, &self.context.time_zone)
        {
            let mut left = chunks(&self.context);
            let mut right = chunks(ctx);
            let mut a = Vec::with_capacity(4096);
            let mut b = Vec::with_capacity(4096);
            let mut state = [0; 2];
            let mut tail = [0; 704];
            loop {
                a.clear();
                b.clear();
                a.extend(left.by_ref().take(4096));
                b.extend(right.by_ref().take(4096));
                if a.is_empty() && b.is_empty() {
                    break;
                }
                dispatch(k::cp_clocks_context_chunk(&a, &b, &mut state, &mut tail))?;
            }
            dispatch(k::cp_clocks_stage_stream(
                &mut rows,
                &mut bytes,
                &mut effects,
                now_ms,
                &self.meta,
                &meta,
                &state,
                &tail,
                true,
            ))?;
        } else {
            dispatch(k::cp_live_times_stage_context(
                &mut rows,
                &mut bytes,
                &mut effects,
                now_ms,
                &self.meta,
                &meta,
                &self.key,
                &key,
                true,
            ))?;
        }
        let mut cursor = [0; 5];
        let mut role = false;
        let mut result = Ok(());
        let mutated = loop {
            let cmd =
                k::cp_clocks_advance(&rows, &effects, &mut cursor, role, result.is_err()).unwrap();
            let id = slot(cursor[2]);
            let text =
                || core::str::from_utf8(&bytes[cursor[3] as usize..cursor[4] as usize]).unwrap();
            result = match cmd {
                0 => break false,
                1 => turn.set_text_reservation(id, None),
                2 => turn.set_text_reservation(id, Some(text())),
                3 => turn.text_present(id, true),
                4 => turn.set_text(id, text()),
                5 => names.show(id, true),
                6 => turn.set_text(id, ""),
                7 => turn.text_present(id, false),
                8 => names.show(id, false),
                9 => {
                    role = names.role(id).is_some();
                    Ok(())
                }
                10 => return Err(result.err().unwrap_or(CoreFault::InvalidPlan)),
                11 => break true,
                _ => return Err(CoreFault::InvalidPlan),
            }
        };
        dispatch(k::cp_clocks_layout(&rows, 0, &mut sizes))?;
        rows.truncate(sizes[0] as usize);
        bytes.truncate(sizes[1] as usize);
        Ok((
            Self {
                context: ctx.clone(),
                meta,
                key,
                rows,
                bytes,
            },
            mutated,
        ))
    }
}
