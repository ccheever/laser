// Scripts with a step that is not valid where it stands. check.sh and the
// adapter workspaces (oracle/adapter/prepare.sh) copy this file into
// exact-store-faults/tests, so the original Rust explorer states the answers
// and oracle/advance.sh records the K port's transcripts of the same runs.
mod log;

use exact_store_faults::{explore, Call, Durability::*, Edit, Limits, Rule, Step};
use log::{Defect, Log};

type Correct = Log<{ Defect::None as u8 }>;

const LIMITS: Limits = Limits {
    exhaustive: 96,
    samples: 16,
};

fn put(key: u8) -> Vec<Edit> {
    vec![Edit::Put(vec![key], vec![key])]
}

fn corrupt(commit: usize, offset: u64) -> Step {
    Step::Corrupt {
        commit,
        file: 2,
        offset,
        bit: 0,
        must_refuse: false,
    }
}

fn witness(witness: std::ops::Range<usize>) -> Step {
    Step::CorruptAfterFlush {
        commit: 1,
        file: 2,
        offset: 4131,
        bit: 0,
        witness,
    }
}

fn invalid(index: usize, script: &[Step]) {
    let finding = explore::<Correct>(17, script, LIMITS).expect_err("an invalid step was run");
    println!("{finding} {:?}", finding.report);
    assert_eq!(finding.rule, Rule::Input);
    assert_eq!(
        finding.line,
        format!("seed=17 point={index}/before choices=- rule=Input")
    );
}

#[test]
fn invalid_steps() {
    let one = Step::Commit(Strict, put(1));
    invalid(1, &[one.clone(), Step::Takeover(1)]);
    invalid(1, &[Step::Takeover(2), Step::Takeover(3)]);
    invalid(0, &[Step::Stale(Strict, put(1))]);
    invalid(1, &[one.clone(), corrupt(0, 4131)]);
    invalid(1, &[one.clone(), corrupt(2, 4131)]);
    invalid(1, &[one.clone(), corrupt(1, 1 << 40)]);
    invalid(1, &[one.clone(), witness(8192..8192)]);
    invalid(1, &[one.clone(), witness(8193..8200)]);
    invalid(1, &[one.clone(), witness(0..4096)]);
    invalid(1, &[one.clone(), witness(1 << 20..(1 << 20) + 4)]);
    invalid(0, &[Step::Refuse(Call::Truncate, Strict, put(1))]);
    invalid(0, &[Step::Refuse(Call::InsideFlush, Strict, put(1))]);
    invalid(
        1,
        &[
            Step::Refuse(Call::Write, Strict, put(1)),
            Step::Refuse(Call::Write, Strict, put(2)),
        ],
    );
}
