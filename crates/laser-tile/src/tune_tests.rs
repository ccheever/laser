use crate::tune::*;
use crate::*;
use laser_core::Json;
use std::{collections::BTreeMap, path::Path, time::Duration};
pub(super) const ADD: &str = include_str!("../examples/vector_add.tile");

#[derive(Default)]
pub(super) struct Fake {
    pub(super) corrupt: bool,
    pub(super) corrupt_after_validation: bool,
    pub(super) drift: bool,
    pub(super) calls: BTreeMap<usize, usize>,
    pub(super) timed: Vec<usize>,
}
impl Device for Fake {
    fn execute(
        &mut self,
        program: &Program,
        _: &[String],
        buffers: &mut Buffers,
        runs: usize,
        _: Duration,
    ) -> Result<DeviceBenchmark> {
        let threads = program.stages()[0].options.threads_per_threadgroup;
        let (Buffer::F32(a), Buffer::F32(b)) = (&buffers["A"], &buffers["B"]) else {
            unreachable!()
        };
        let mut c = a.iter().zip(b).map(|(a, b)| a + b).collect::<Vec<_>>();
        if self.corrupt || (self.corrupt_after_validation && runs > 1) {
            c[0] += 1.0;
        }
        buffers.insert("C".into(), Buffer::F32(c));
        let epoch = self.calls.entry(threads).or_default();
        let seconds = if runs == 1 {
            1.0
        } else {
            self.timed.push(threads);
            let t = if threads == 32 {
                if self.drift && *epoch == 1 { 5.0 } else { 1.0 }
            } else {
                2.0
            };
            *epoch += 1;
            t
        };
        Ok(DeviceBenchmark {
            last: DeviceRun {
                device: "fake CPU".into(),
                gpu_start_seconds: 0.0,
                gpu_end_seconds: seconds,
                device_seconds: seconds,
                driver_path: "fake".into(),
            },
            samples_seconds: vec![seconds; runs],
            warmup_runs: 5,
            load_before: vec![0.0; 3],
            load_after: vec![0.0; 3],
        })
    }
}
#[test]
fn post_timing_disagreement_retains_samples_and_excludes_candidate() {
    let dir = scratch();
    let path = dir.0.join("schedule.json");
    let mut fake = Fake {
        corrupt_after_validation: true,
        ..Fake::default()
    };
    let result = run(&mut fake, &path);
    assert_eq!(result.winner, None);
    assert!(!path.exists());
    assert_eq!(fake.timed, vec![32, 64]);
    let rows = std::fs::read_to_string(result.journal)
        .unwrap()
        .lines()
        .map(|line| Json::parse(line).unwrap())
        .collect::<Vec<_>>();
    let samples = rows
        .iter()
        .filter(|r| r.get("event").and_then(Json::as_str) == Some("samples"))
        .collect::<Vec<_>>();
    assert_eq!(samples.len(), 2);
    assert!(
        samples
            .iter()
            .all(|r| r.get("samples_seconds").unwrap().as_array().unwrap().len() == 25)
    );
    assert!(samples.iter().all(|r| {
        r.get("agreement_error")
            .unwrap()
            .get("code")
            .and_then(Json::as_str)
            == Some("E_AGREEMENT")
    }));
}

#[test]
fn schedule_parameters_cannot_silently_round_during_json_replay() {
    let kernel = parse(ADD).unwrap();
    let mut values = space().enumerate().unwrap().remove(0);
    values.insert("N".into(), "9007199254740993".into());
    assert!(Schedule::from_values(&kernel, &values).is_err());
}
pub(super) fn space() -> SearchSpace {
    SearchSpace {
        fixed: [("N", "19"), ("BN", "8")]
            .into_iter()
            .map(|(n, v)| (n.into(), v.into()))
            .collect(),
        axes: vec![("THREADS".into(), vec!["32".into(), "64".into()])],
    }
}
pub(super) fn scratch() -> crate::host::Scratch {
    crate::host::Scratch::new(&std::env::temp_dir()).unwrap()
}
pub(super) fn run(fake: &mut Fake, output: &Path) -> SearchResult {
    search_with(
        ADD,
        Path::new("vector_add.tile"),
        &space(),
        &SearchOptions::default(),
        output,
        fake,
        false,
    )
    .unwrap()
}

#[test]
fn checker_failure_is_rejected_before_any_device_call() {
    let kernel = parse(ADD).unwrap();
    let s = Schedule::from_values(&kernel, &space().enumerate().unwrap()[0]).unwrap();
    let instance = instantiate(&kernel, &s.parameters).unwrap();
    let mut program = lower_schedule(&instance, &s).unwrap();
    if let Program::Single(p) = &mut program {
        p.grid[1] += 1;
    }
    let mut fake = Fake::default();
    let result = admit(instance, program, &mut BTreeMap::new())
        .and_then(|p| dispatch(&p, &mut fake, 1, Duration::from_secs(1)));
    assert!(result.unwrap_err().code.starts_with("E_CHECK_"));
    assert!(fake.calls.is_empty());
    assert!(fake.timed.is_empty());
}
#[test]
fn disagreeing_candidate_is_recorded_and_never_timed() {
    let dir = scratch();
    let path = dir.0.join("schedule.json");
    let mut fake = Fake {
        corrupt: true,
        ..Fake::default()
    };
    let result = run(&mut fake, &path);
    assert_eq!(result.winner, None);
    assert!(!path.exists());
    assert!(fake.timed.is_empty());
    assert!(
        result
            .candidates
            .iter()
            .all(|r| r.rejection.as_ref().unwrap().code == "E_AGREEMENT")
    );
    let journal = std::fs::read_to_string(result.journal).unwrap();
    assert!(journal.contains("E_AGREEMENT"));
    assert!(!journal.contains("\"event\":\"samples\""));
}
#[test]
fn unstable_fastest_pooled_median_is_never_selected() {
    let dir = scratch();
    let mut fake = Fake {
        drift: true,
        ..Fake::default()
    };
    let result = run(&mut fake, &dir.0.join("schedule.json"));
    assert_eq!(result.winner, Some(1));
    assert_eq!(result.candidates[0].median_seconds, Some(1.0));
    assert!(result.candidates[0].unstable);
    assert_eq!(fake.timed, vec![32, 64, 64, 32, 32, 64]);
    assert_eq!(result.candidates[0].samples.len(), 3);
}
#[test]
fn replay_is_exact_and_rejects_changed_choices_source_and_dispatch() {
    let dir = scratch();
    let path = dir.0.join("schedule.json");
    let result = run(&mut Fake::default(), &path);
    let value = Json::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let replay = replay_with(&value, &mut Fake::default(), false).unwrap();
    assert_eq!(
        replay.get("schedule"),
        result.schedule.as_ref().unwrap().get("schedule")
    );
    assert_eq!(replay.get("evidence"), value.get("evidence"));
    let mut altered = value.clone();
    let mut choices = altered.get("schedule").unwrap().clone();
    choices.set("threads", 64usize);
    altered.set("schedule", choices);
    let mut fake = Fake::default();
    assert!(replay_with(&altered, &mut fake, false).is_err());
    assert!(fake.calls.is_empty());
    let mut altered = value.clone();
    let mut provenance = altered.get("provenance").unwrap().clone();
    provenance.set("source", "changed");
    altered.set("provenance", provenance);
    assert!(replay_with(&altered, &mut fake, false).is_err());
    assert!(fake.calls.is_empty());
    let mut corrupt = Fake {
        corrupt: true,
        ..Fake::default()
    };
    assert_eq!(
        replay_with(&value, &mut corrupt, false).unwrap_err().code,
        "E_AGREEMENT"
    );
    assert!(corrupt.timed.is_empty());
}
#[test]
fn exhaustive_space_and_epoch_order_have_no_pruning() {
    let mut s = space();
    s.axes
        .push(("MATMUL".into(), vec!["scalar".into(), "mpp".into()]));
    let values = s.enumerate().unwrap();
    assert_eq!(values.len(), 4);
    for n in 2..20 {
        let ids = (0..n).collect::<Vec<_>>();
        let mut previous = vec![];
        for epoch in 0..8 {
            let mut order = epoch_order(&ids, epoch);
            assert_ne!(order, previous);
            previous = order.clone();
            order.sort();
            assert_eq!(order, ids);
        }
    }
}
#[test]
fn fast_gemv_reference_matches_interpreter_including_padding() {
    let kernel = parse(include_str!("../examples/q4_matvec_search.tile")).unwrap();
    for (rows, q) in [(1, 1), (2, 3), (3, 9)] {
        let v = [
            ("M".into(), "7".into()),
            ("Q".into(), q.to_string()),
            ("BB".into(), "8".into()),
            ("THREADS".into(), "64".into()),
            ("GEMV_ROWS".into(), rows.to_string()),
            ("GEMV_UNROLL".into(), "2".into()),
        ]
        .into();
        let schedule = Schedule::from_values(&kernel, &v).unwrap();
        let instance = instantiate(&kernel, &schedule.parameters).unwrap();
        let input = synthetic_buffers(&instance);
        let expected = crate::tune_reference::reference(&instance, &input).unwrap();
        let mut actual = input;
        interpret(&instance, &mut actual).unwrap();
        assert_eq!(expected["Y"], actual["Y"]);
        lower_schedule(&instance, &schedule)
            .unwrap()
            .check()
            .unwrap();
    }
}
#[test]
fn search_rejects_incomplete_epochs_before_creating_evidence() {
    let dir = scratch();
    let output = dir.0.join("s.json");
    let opts = SearchOptions {
        epochs: 1,
        ..SearchOptions::default()
    };
    assert!(
        search_with(
            ADD,
            Path::new("x"),
            &space(),
            &opts,
            &output,
            &mut Fake::default(),
            false
        )
        .is_err()
    );
    assert!(!output.with_extension("jsonl").exists());
}
