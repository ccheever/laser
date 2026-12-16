use ses_bindings as k;

impl Between {
    pub(super) fn row(&self, turn: usize) -> k::SesBetween {
        let (tag, arrival, change, src) = match self {
            Self::Call { edit, source, .. } => (0, false, edit.is_some(), source.as_ref()),
            Self::Resize(_, a) => (1, a.is_some(), false, None),
            Self::ResetPresentation => (2, false, false, None),
        };
        let source = src
            .map(|s| {
                k::ses_history_source(matches!(s, SourceEdit::Argument(..)), 1)
                    .unwrap()
                    .payload
            })
            .unwrap_or_default();
        k::ses_between_new(turn as u64, tag, 1, arrival.into(), change.into(), source).unwrap()
    }

    pub(crate) fn call(&self) -> Option<&Op> {
        if k::ses_between_call(&self.row(0)).unwrap() == 0 {
            return None;
        }
        Some(match self {
            Self::Call { op, .. } => op,
            Self::Resize(op, _) => op,
            _ => unreachable!(),
        })
    }

    pub(super) fn edit(&self) -> Option<&str> {
        if k::ses_between_edit(&self.row(0)).unwrap() == 0 {
            return None;
        }
        let Self::Call {
            edit: Some(text), ..
        } = self
        else {
            unreachable!()
        };
        Some(text)
    }
}
