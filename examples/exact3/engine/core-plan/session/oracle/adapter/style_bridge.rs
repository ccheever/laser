pub(super) struct StyleProvider {
    token: u64,
    loan: Box<dyn crate::BoundStyle>,
}

impl StyleProvider {
    pub(super) fn prepare(
        selection: u32,
        id: exact_plan::BindingsId,
        field: super::Field,
        unit: Option<&crate::StyleUnit>,
        plan: &super::Plan,
        row: &exact_plan::BindingsRow,
    ) -> Result<Option<Box<Self>>, String> {
        let kind = match field {
            super::Field::Style(..) => 1,
            super::Field::HostStyle(_) => 2,
            _ => 0,
        };
        #[cfg(test)]
        if kind != 0 && std::env::var("CP_STYLE_FAULT").as_deref() == Ok("skip") {
            return Err("skipped style binding".into());
        }
        let call = native::ffi::cp_session_style_start(
            selection, id.0, kind, unit.is_some(), plan.code(row.expr),
        ).unwrap();
        let request = (call & 255) as u32;
        let bind = match request {
            0 => return Ok(None),
            1 => unit.unwrap().bind,
            2 => unit.unwrap().paint.and_then(|paint| paint.bind),
            8 => return Err("link the computed style".into()),
            _ => panic!("invalid style binding request"),
        };
        let loan = bind.and_then(|f| f(plan, row, unit.unwrap().parse));
        let token = native::ffi::cp_session_style_reply(call, request, loan.is_some()).unwrap();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K style prepare {} {call} {token}", id.0);
        }
        match token & 255 {
            3 => Ok(Some(Box::new(Self {token, loan: loan.unwrap()}))),
            9 => Err(format!("unrepresented style alternative for {}", crate::binding_name(row))),
            _ => panic!("invalid style binding reply"),
        }
    }

    pub(super) fn publish(
        &self,
        selection: u32,
        id: exact_plan::BindingsId,
        plan: &super::Plan,
        paint: Option<&crate::paint::PaintRows>,
        turn: &mut super::Turn<'_>,
        site: super::SlotId,
        field: super::Field,
        value: Option<&super::Value>,
        journal: &mut Vec<String>,
        view: u32,
    ) -> Result<(), super::CoreFault> {
        let action = native::ffi::cp_session_style_publish(
            self.token, id.0, selection, value.is_some(),
        ).unwrap();
        #[cfg(test)]
        let action = if std::env::var("CP_STYLE_FAULT").as_deref() == Ok("reply") {
            10
        } else {
            action
        };
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K style publish {} {} {action}", id.0, self.token);
        }
        match action {
            4 | 5 => self.loan.publish(plan, paint, turn, site, field, value.unwrap(), journal, view),
            10 => Err(super::CoreFault::InvalidPlan),
            11 => Err(super::CoreFault::TypeMismatch),
            _ => panic!("invalid style publication"),
        }
    }
}
