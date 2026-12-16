// Preserve each Rust loan until the selected allocation or retention
// completes. Only std exposes foreign (Rc) plans alongside PlanRef.
enum PlanInput<'a> {
    Value(Plan),
    Handle(PlanRef),
    Shared(&'a PlanRef),
    Loan(&'a Plan),
}

fn acquire(input: PlanInput<'_>, source: u32, borrowed: bool) -> PlanRef {
    let op = k::cp_links_into_plan(source, borrowed).unwrap();
    let mut owner = plans();
    let (handle, payload, moved) = match (op, input) {
        (0, PlanInput::Value(plan)) => (0, owner.provide(plan), None),
        (1, PlanInput::Handle(h)) => (h.0, 0, Some(h)),
        (2, PlanInput::Shared(h)) => (h.0, 0, None),
        (3, PlanInput::Loan(p)) => (0, owner.provide(p.clone()), None),
        _ => unreachable!(),
    };
    let next = owner.table.take(0, op, handle, payload).unwrap();
    if next == 0 {
        if payload != 0 { owner.retire(payload); }
        drop(owner);
        panic!("plan provider refused conversion");
    }
    drop(owner);
    if let Some(h) = moved {
        assert_eq!(next, h.0);
        return h;
    }
    PlanRef(next)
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
