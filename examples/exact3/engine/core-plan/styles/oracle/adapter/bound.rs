
struct PreparedStyle {
    binding: u32,
    kind: u32,
    status: u32,
    loan: Box<dyn BoundStyle>,
}

impl BoundStyle for PreparedStyle {
    fn publish(
        &self,
        plan: &Plan,
        paint: Option<&crate::paint::PaintRows>,
        turn: &mut Turn<'_>,
        site: SlotId,
        field: crate::support::Field,
        value: &Value,
        journal: &mut Vec<String>,
        view: u32,
    ) -> Result<(), CoreFault> {
        let request = crate::styles::ffi::cp_bound_style_publish(
            self.binding, self.kind, self.status, self.binding, true, true
        ).unwrap();
        match request {
            4 | 5 => self.loan.publish(plan, paint, turn, site, field, value, journal, view),
            10 => Err(CoreFault::InvalidPlan),
            11 => Err(CoreFault::TypeMismatch),
            _ => unreachable!(),
        }
    }
}
