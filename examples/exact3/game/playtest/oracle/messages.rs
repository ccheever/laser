use crate::*;
mod original {
    use crate::{ErrorPhase, PlaytestError};
    use std::fmt::Write as _;
    include!(concat!(env!("WORK"), "/envelope.rs"));
    include!(concat!(env!("WORK"), "/quote.rs"));
}
pub fn run() {
    use PlaytestError::*;
    let text = "line1\nline2\t\"🍂#%";
    let x = 123;
    let y = 456;
    let errors = [
        InitFailed(text.into()),
        BudgetExceeded {
            requested: x,
            limit: y,
        },
        InvalidStopCondition(text.into()),
        NonFiniteInput(text),
        InvalidScale(text.into()),
        InvalidCoordinate(text.into()),
        InputRefused(text.into()),
        CheckpointLimitReached { limit: x as usize },
        UnknownCheckpoint(text.into()),
        PausedWorldCannotExportDrive {
            tick: exact_game_core::Tick(x),
        },
        NoLookProvider,
        OwnerNotVisible(text.into()),
        OwnerOccluded { occluders: vec![] },
        GestureOwned {
            player: x as u8,
            owner: text.into(),
        },
        GestureRetired(text.into()),
        InvalidGestureId(text.into()),
        InvalidJson(text.into()),
        LineTooLarge {
            bytes: x as usize,
            limit: y as usize,
        },
    ];
    for (i, e) in errors.into_iter().enumerate() {
        let mut row = vec![i as u8, e.default_phase() as u8];
        row.extend((if i == 12 { 0 } else { x }).to_le_bytes());
        row.extend(y.to_le_bytes());
        clock::field(&mut row, text.as_bytes());
        row.extend(e.to_string().as_bytes());
        emit("message", &row);
        let mut names = vec![i as u8, e.default_phase() as u8];
        clock::field(&mut names, e.code().as_bytes());
        names.extend(e.default_phase().as_str().as_bytes());
        emit("names", &names);
        for applied in [false, true] {
            let phase = if applied {
                ErrorPhase::Execute
            } else {
                e.default_phase()
            };
            let id = applied.then_some("42");
            let failed = applied.then_some(3);
            let mut row = vec![applied as u8];
            clock::field(&mut row, e.code().as_bytes());
            clock::field(&mut row, phase.as_str().as_bytes());
            clock::field(&mut row, original::quote(&e.to_string()).as_bytes());
            row.extend(original::format_error(id, u64::MAX, &e, phase, applied, failed).as_bytes());
            emit("envelope", &row);
        }
    }
}
