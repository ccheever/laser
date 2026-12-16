include!("binding_wire.rs");

pub(super) fn property(mask: u32, err: super::CoreFault) -> Result<(), super::CoreFault> {
    let bad_style = matches!(err, super::CoreFault::MalformedStyle);
    if native::ffi::cp_session_property_error(mask, bad_style).unwrap() { Err(err) } else { Ok(()) }
}

pub(super) fn initial(field: super::Field, outcome: Result<super::Value, super::Trap>, themed: bool)
    -> Result<(Option<super::Value>, bool), super::Trap> {
    let (tag, kind) = binding_field(field);
    let status = binding_status(outcome.as_ref().err());
    match native::ffi::cp_session_binding(0, tag, kind, status, themed).unwrap() {
        1 => Ok((Some(outcome.unwrap()), false)),
        2 => Ok((None, false)),
        3 => Ok((Some(outcome.unwrap()), true)),
        6 | 9 => Err(outcome.unwrap_err()),
        code => panic!("initial binding {code}"),
    }
}

pub(super) struct Target(u32, u32, u32, usize);

impl Target {
    pub(super) fn project(target: &super::Destination) -> Self {
        use super::Destination::*;
        match *target {
            Property(_, field, id) => {
                let (tag, kind) = binding_field(field);
                Self(0, tag, kind, id.0 as usize)
            }
            Style(.., id) => Self(1, 0, 0, id.0 as usize),
            Derive(.., id) => Self(2, 0, 0, id.0 as usize),
            Resource(id) => Self(3, 0, 0, id),
        }
    }

    pub(super) fn scope(&self, ordered: bool, data: bool) -> u64 {
        native::ffi::cp_session_binding_scope(self.0, ordered, data, self.3 as u32).unwrap()
    }

    pub(super) fn outcome(&self, outcome: Result<super::Value, super::Trap>, themed: bool)
        -> Result<(u32, Option<super::Value>), super::Trap> {
        use super::ReadSite;
        let status = binding_status(outcome.as_ref().err());
        match native::ffi::cp_session_binding(self.0, self.1, self.2, status, themed).unwrap() {
            action @ (1 | 3..=5) => Ok((action, Some(outcome.unwrap()))),
            2 => Ok((2, None)),
            6 => Err(outcome.unwrap_err().at(ReadSite::Binding(exact_plan::BindingsId(self.3 as u32)))),
            7 => Err(outcome.unwrap_err().at(ReadSite::Derive(exact_plan::DerivesId(self.3 as u32)))),
            8 => Err(outcome.unwrap_err().at(ReadSite::Resource(self.3))),
            9 => Err(outcome.unwrap_err()),
            code => panic!("settled binding {code}"),
        }
    }
}
