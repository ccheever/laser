    pub fn pacing(&self) -> Pacing {
        let (kind, reason, report) = match self {
            Paced::Off(reason) => (0, *reason, None),
            Paced::Link(_) => (1, "", None),
            Paced::Stopping(pacer, reason) => {
                (2, *reason, pacer.shared.slot().detached.as_ref().map(Result::is_ok))
            }
            Paced::Undetached(_) => (3, "", None),
        };
        match gm_detach::gm_pacing_status(kind, report.is_some(), report.unwrap_or(false)).unwrap() {
            0 => Pacing::NextDrawable(reason),
            1 => Pacing::DisplayLink,
            2 => Pacing::Stopping(reason),
            3 => Pacing::Undetached,
            _ => unreachable!(),
        }
    }
    pub fn layer_free(&self) -> bool {
        matches!(self.pacing(), Pacing::NextDrawable(_))
    }
