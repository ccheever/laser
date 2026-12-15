impl Expected {
    fn goal(&self) -> crate::ho_input::Goal<'_> {
        use crate::ho_input::Goal;
        match self {
            Self::Any => Goal(0, None, "", None),
            Self::Ty(t) => Goal(1, Some(t), "", None),
            Self::ViewNode => Goal(2, None, "", None),
            Self::StyleValue => Goal(3, None, "", None),
            Self::NumericOrString => Goal(4, None, "", None),
            Self::ListOf => Goal(5, None, "", None),
            Self::OptionOf => Goal(6, None, "", None),
            Self::ActionFor { event, control } => Goal(7, None, event, control.as_deref()),
        }
    }
}
