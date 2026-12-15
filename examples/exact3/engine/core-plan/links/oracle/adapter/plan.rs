// Preserve each Rust loan until the selected allocation or retention
// completes. Only std exposes foreign (Rc) plans alongside PlanRef.
enum PlanInput<'a> {
    Value(Plan),
    Handle(PlanRef),
    Shared(&'a PlanRef),
    Loan(&'a Plan),
}

fn acquire(input: PlanInput<'_>, source: u32, borrowed: bool) -> PlanRef {
    match (k::cp_links_into_plan(source, borrowed).unwrap(), input) {
        (0, PlanInput::Value(plan)) => PlanRef::new(plan),
        (1, PlanInput::Handle(handle)) => handle,
        (2, PlanInput::Shared(handle)) => PlanRef::clone(handle),
        (3, PlanInput::Loan(plan)) => PlanRef::new(plan.clone()),
        _ => unreachable!(),
    }
}

impl IntoPlan for PlanRef {
    fn into_plan(self) -> PlanRef {
        acquire(PlanInput::Handle(self), 1, false)
    }
}
impl IntoPlan for &PlanRef {
    fn into_plan(self) -> PlanRef {
        acquire(PlanInput::Shared(self), 1, true)
    }
}
#[cfg(not(exact_core_no_std))]
impl IntoPlan for alloc::rc::Rc<Plan> {
    fn into_plan(self) -> PlanRef {
        acquire(PlanInput::Loan(&self), 2, false)
    }
}
#[cfg(not(exact_core_no_std))]
impl IntoPlan for &alloc::rc::Rc<Plan> {
    fn into_plan(self) -> PlanRef {
        acquire(PlanInput::Loan(self), 2, true)
    }
}
impl IntoPlan for Plan {
    fn into_plan(self) -> PlanRef {
        acquire(PlanInput::Value(self), 0, false)
    }
}
impl IntoPlan for &Plan {
    fn into_plan(self) -> PlanRef {
        acquire(PlanInput::Loan(self), 0, true)
    }
}
