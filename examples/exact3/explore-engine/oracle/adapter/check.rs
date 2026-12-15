use crate::{Boundary, CannotTake, Harness, Prepared, Subject, ffi::*, pack};
use exact_model::{DoorSubject, Model, PressMode, Schedule, Verdict};
use std::collections::BTreeMap;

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

const REASONS: [&str; 8] = [
    "the native task or mutation supersedes its pending instance; the fixture asks for independent work",
    "oracle models running sessions only",
    "the fixture has no owner-pause input",
    "the posted comparison drives posted presses only",
    "the fixture has no reload input",
    "the fixture has no durable checkpoint import",
    "Contract work belongs to the mounted root; child unmount cannot retire its request",
    "the fixture has one mounted sender bound to its requesting owner",
];
const SLOTS: [&str; 13] = [
    "p0",
    "p1",
    "p2",
    "visible",
    "divisor",
    "primary",
    "secondary",
    "again",
    "serial",
    "armed",
    "timerValue",
    "timerFailed",
    "timerRefuse",
];

fn text(m: &[u64], key: u32) -> String {
    let mut dst = [0; 96];
    let n = ee_expected_text(m, key, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
struct Rows {
    index: Vec<u32>,
    bytes: Vec<u8>,
}
impl Rows {
    fn new() -> Self {
        Self {
            index: vec![0; 6],
            bytes: vec![0; 128],
        }
    }
    fn compare<T: std::fmt::Debug>(&mut self, step: usize, channel: u32, a: &T, b: &T) {
        let (x, y) = (format!("{a:?}"), format!("{b:?}"));
        loop {
            match ee_report(
                &mut self.index,
                &mut self.bytes,
                step.try_into().unwrap(),
                channel,
                x.as_bytes(),
                y.as_bytes(),
            )
            .unwrap()
            {
                1 | 2 => return,
                0 => {
                    self.index.resize(self.index.len() * 2, 0);
                    self.bytes.resize(self.bytes.len() * 2, 0);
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
        let mut model = Model::new(prepared.app, 100, PressMode::Posted);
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
                        lacks: REASONS[reason as usize - 1].into(),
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
                2 => {}
                v => {
                    let a = Verdict::ALL[v as usize - 3];
                    let b = observed.unwrap();
                    rows.compare(step, 0, &a, &b);
                }
            }
            if let Some(host) = &engine.host {
                let mut calls = vec![];
                for i in 0.. {
                    let code = ee_call(&m, i).unwrap() as usize;
                    if code == 0 {
                        break;
                    }
                    calls.push((
                        SLOTS[code & 15].into(),
                        ["reply", "mutate"][code >> 4].into(),
                        vec![6, 0, 0, 0, 0],
                    ));
                }
                let mut writes = BTreeMap::new();
                for (key, name) in SLOTS.iter().enumerate() {
                    let value = text(&m, key as u32);
                    if !value.is_empty() {
                        writes.insert((*name).to_string(), vec![value]);
                    }
                }
                let deadline = (m[12] != 0).then_some(m[12]);
                let actual = &host.effects;
                rows.compare(step, 1, &calls, &actual.calls);
                rows.compare(step, 2, &writes, &actual.writes);
                rows.compare(step, 3, &deadline, &actual.deadline);
                rows.compare(step, 4, &text(&m, 13), &host.content);
            }
        }
        report.differences = rows.finish();
        report.blocked_steps = counts[0] as _;
        report.compared = counts[2] as _;
        report
    }
}
