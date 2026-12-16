use crate::host::Effects;
use crate::{Boundary, CannotTake, Harness, Prepared, Subject, ffi::*, pack};
use exact_model::{PressMode, Schedule, Verdict};

#[derive(Debug, Default)]
pub struct Comparison {
    pub differences: Vec<Difference>,
    pub reference_cannot_take: Option<CannotTake>,
    pub engine_cannot_take: Option<CannotTake>,
    pub not_driven: Vec<(usize, &'static str)>,
    pub compared: usize,
    pub blocked_steps: usize,
}

#[derive(Debug)]
pub struct Difference {
    pub kind: String,
    pub step: usize,
    pub detail: String,
}

struct Rows {
    index: Vec<u32>,
    a: Vec<u8>,
    b: Vec<u8>,
    bytes: Vec<u8>,
}
impl Rows {
    fn new() -> Self {
        Self {
            index: vec![0; 6],
            a: vec![0; 128],
            b: vec![0; 128],
            bytes: vec![0; 128],
        }
    }
    fn compare(
        &mut self,
        step: usize,
        m: &[u64],
        result: u32,
        actual: Verdict,
        host: Option<(&Effects, &str)>,
    ) {
        let empty = Effects::default();
        let (e, content) = host.unwrap_or((&empty, ""));
        loop {
            match ee_channels(
                m,
                step.try_into().unwrap(),
                result,
                actual as _,
                host.is_some(),
                &e.calls.rows,
                &e.calls.data,
                &e.writes.rows,
                &e.writes.data,
                e.deadline.is_some(),
                e.deadline.unwrap_or_default(),
                content.as_bytes(),
                &mut self.a,
                &mut self.b,
                &mut self.index,
                &mut self.bytes,
            )
            .unwrap()
            {
                1 => return,
                0 => {
                    self.index
                        .resize(crate::capacity::grow(self.index.len()), 0);
                    for buf in [&mut self.bytes, &mut self.a, &mut self.b] {
                        buf.resize(crate::capacity::grow(buf.len()), 0);
                    }
                }
                _ => unreachable!("invalid comparison channel"),
            }
        }
    }
    fn finish(self) -> Vec<Difference> {
        let text = |a: u32, b: u32| {
            String::from_utf8(self.bytes[a as usize..b as usize].to_vec()).unwrap()
        };
        self.index[2..]
            .chunks_exact(4)
            .take(self.index[0] as usize)
            .map(|r| Difference {
                step: r[0] as usize,
                kind: text(r[1], r[2]),
                detail: text(r[2], r[3]),
            })
            .collect()
    }
}

impl Harness {
    pub fn compare(&self, prepared: &Prepared, schedule: &Schedule) -> Comparison {
        self.compare_on(prepared, schedule, self.subject(PressMode::Posted))
    }

    pub(crate) fn compare_on<E: Boundary>(
        &self,
        prepared: &Prepared,
        schedule: &Schedule,
        mut engine: Subject<'_, E>,
    ) -> Comparison {
        let mut report = Comparison::default();
        let mut counts = [0; 5];
        let mut rows = Rows::new();
        let mut m = vec![0; 96 + 10 * schedule.commands.len()];
        assert!(ee_expect_new(&mut m, prepared.app as _, prepared.host() as _).unwrap());
        let mut model = crate::session::Session::new(prepared.app, PressMode::Posted);
        for (step, command) in schedule.commands.iter().enumerate() {
            let mut expected = None;
            let sides = ee_sides(&counts).unwrap();
            if sides & 1 != 0 {
                let before = pack::observation(&model.observe());
                let cmd = pack::pack(command);
                let mut candidate = model.clone();
                let witness = candidate.step(command.clone());
                let preview: Vec<_> = witness
                    .waited
                    .iter()
                    .map(|w| w.verdict as u64)
                    .chain([witness.verdict as u64])
                    .collect();
                let reason = ee_reference_gate(&m, &before, &cmd, &preview).unwrap();
                if reason != 0 {
                    report.reference_cannot_take = Some(CannotTake {
                        transition: command.to_text(),
                        lacks: {
                            let mut dst = [0; 128];
                            let n = ee_reference_reason(reason, &mut dst).unwrap();
                            String::from_utf8(dst[..n as usize].to_vec()).unwrap()
                        },
                    });
                } else {
                    let releases = witness.records.last().map_or(&[][..], |r| &r.released[..]);
                    expected = Some(
                        ee_expect(
                            &mut m,
                            &before,
                            &pack::observation(&witness.observation),
                            &cmd,
                            releases,
                            witness.verdict as _,
                        )
                        .unwrap(),
                    );
                    model = candidate;
                }
            }
            let mut observed = None;
            if sides & 2 != 0 {
                match engine.try_step(command.clone()) {
                    Ok(r) => observed = Some(r.verdict),
                    Err(e) => report.engine_cannot_take = Some(e),
                }
            }
            let result = ee_finish_step(
                &mut counts,
                step.try_into().unwrap(),
                expected.is_some(),
                observed.is_some(),
                engine.not_driven().is_some(),
                engine.cancelled_work(),
                expected.unwrap_or(0),
                observed.unwrap_or(Verdict::Idle) as _,
            )
            .unwrap();
            match result {
                0 => continue,
                1 => {
                    report.not_driven.push((step, engine.not_driven().unwrap()));
                    continue;
                }
                _ => rows.compare(
                    step,
                    &m,
                    result,
                    observed.unwrap(),
                    engine
                        .host
                        .as_ref()
                        .map(|h| (&h.effects, h.content.as_str())),
                ),
            }
        }
        report.differences = rows.finish();
        report.blocked_steps = counts[0] as _;
        report.compared = counts[2] as _;
        report
    }
}
