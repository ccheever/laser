    fn kind(&self) -> u32 {
        match self {
            Self::Off(_) => 0,
            Self::Link(_) => 1,
            Self::Stopping(..) => 2,
            Self::Undetached(_) => 3,
        }
    }
    pub fn pacing(&self) -> Pacing {
        let (reason, report) = match self {
            Self::Off(r) => (*r, 0),
            Self::Stopping(p, r) => (*r, p.shared.slot().row().detached),
            _ => ("", 0),
        };
        match owner::gm_pacing_state(self.kind(), report).unwrap() {
            0 => Pacing::DisplayLink,
            1 => Pacing::NextDrawable(reason),
            2 => Pacing::Stopping(reason),
            3 => Pacing::Undetached,
            _ => unreachable!(),
        }
    }
    pub fn layer_free(&self) -> bool {
        matches!(self.pacing(), Pacing::NextDrawable(_))
    }
