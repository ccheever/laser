use exact_engine_api::Question;
use ses_bindings as k;

impl Between {
    pub(super) fn capture(&self, turn: usize, rank: u32, rows: &mut [k::SesBetween]) {
        let op = |v: &Op| match v {
            Op::Studio { .. } => 0,
            Op::Sync(Question::SetToken { .. }) => 1,
            Op::SetStyle { .. } => 2,
            _ => 3,
        };
        let (tag, operation, place, arrival, edited) = match self {
            Self::Call {
                edit,
                source,
                op: v,
            } => (
                0,
                op(v),
                match source {
                    None => 0,
                    Some(SourceEdit::Declaration(_)) => 1,
                    Some(SourceEdit::Argument(..)) => 2,
                },
                false,
                edit.is_some(),
            ),
            Self::Resize(v, a) => (1, op(v), 0, a.is_some(), false),
            Self::ResetPresentation => (2, 0, 0, false, false),
        };
        assert!(k::ses_history_capture(
            rows,
            rank,
            turn as u64,
            tag,
            operation,
            place,
            arrival,
            edited
        )
        .unwrap());
    }
    fn row(&self) -> k::SesBetween {
        let mut entries = [k::SesBetween::default()];
        self.capture(0, 0, &mut entries);
        entries[0]
    }
    pub(crate) fn call(&self) -> Option<&Op> {
        if k::ses_between_call(&self.row()).unwrap() == 0 {
            return None;
        }
        Some(match self {
            Self::Call { op, .. } | Self::Resize(op, _) => op,
            _ => unreachable!(),
        })
    }
    pub(super) fn edit(&self) -> Option<&str> {
        if k::ses_between_edit(&self.row()).unwrap() == 0 {
            return None;
        }
        let Self::Call { edit: Some(s), .. } = self else {
            unreachable!()
        };
        Some(s)
    }
}
