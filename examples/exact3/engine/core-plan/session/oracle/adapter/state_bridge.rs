#[derive(Default)]
enum MountedState<const SELECT: u32> {
    #[default]
    Empty,
    Plain(Box<State>),
    Extended(Box<root_font::WithFont>),
}

impl<const SELECT: u32> MountedState<SELECT> {
    fn loan(&self) -> u32 {
        let payload = match self {
            Self::Empty => 0,
            Self::Plain(_) => 1,
            Self::Extended(pair) => 2 + u32::from(pair.1.is_some()),
        };
        port::native::ffi::cp_session_state_borrow(SELECT, payload).unwrap()
    }

    fn as_ref(&self) -> Option<&State> {
        match (self.loan(), self) {
            (1, Self::Plain(state)) => Some(state),
            (2 | 3, Self::Extended(pair)) => Some(&pair.0),
            (0, _) => None,
            _ => panic!("missing selected state loan"),
        }
    }

    fn as_mut(&mut self) -> Option<&mut State> {
        Some(self.parts_mut()?.0)
    }
}
