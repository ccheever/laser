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
fn difference<T: std::fmt::Debug>(step: usize, kind: &str, a: &T, b: &T) -> Option<Difference> {
    let (x, y) = (format!("{a:?}"), format!("{b:?}"));
    ee_difference(x.as_bytes(), y.as_bytes())
        .unwrap()
        .then(|| Difference {
            step,
            kind: kind.into(),
            detail: format!("oracle {x}, engine {y}"),
        })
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
        let mut counts = [0; 3];
        let mut m = vec![0; 96 + 10 * schedule.commands.len()];
        assert!(ee_expect_new(&mut m, prepared.app as _, prepared.host() as _).unwrap());
        let mut model = Model::new(prepared.app, 100, PressMode::Posted);
        for (step, command) in schedule.commands.iter().enumerate() {
            let mut expected = None;
            if report.reference_cannot_take.is_none() {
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
            if report.engine_cannot_take.is_none() {
                match engine.try_step(command.clone()) {
                    Ok(r) => observed = Some(r.verdict),
                    Err(e) => report.engine_cannot_take = Some(e),
                }
            }
            let result = ee_compare(
                &mut counts,
                expected.is_none() || observed.is_none(),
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
                    report.differences.push(Difference {
                        step,
                        kind: format!("verdict/{a:?}/{b:?}"),
                        detail: format!("oracle {a:?}, engine {b:?}"),
                    });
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
                report.differences.extend(
                    [
                        difference(step, "calls", &calls, &actual.calls),
                        difference(step, "writes", &writes, &actual.writes),
                        difference(step, "deadlines", &deadline, &actual.deadline),
                        difference(step, "content", &text(&m, 13), &host.content),
                    ]
                    .into_iter()
                    .flatten(),
                );
            }
        }
        report.blocked_steps = counts[0] as _;
        report.compared = counts[2] as _;
        report
    }
}
