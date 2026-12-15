use contract::resolved_use::UseViews;
use exact_core_engine::CoreEngine;
use exact_plan::{Plan, RegionKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Resource(u64),
    Tail(u64),
    Mutation(u64),
}
impl Target {
    pub(super) fn parts(self) -> (u32, u64) {
        match self {
            Self::Resource(i) => (1, i),
            Self::Tail(i) => (2, i),
            Self::Mutation(i) => (3, i),
        }
    }
    fn tagged(tag: u32, i: u64) -> Self {
        match tag {
            1 => Self::Resource(i),
            2 => Self::Tail(i),
            3 => Self::Mutation(i),
            _ => unreachable!(),
        }
    }
    pub fn of(plan: &Plan, name: &str) -> Option<Self> {
        let (mut row, mut mutation, mut actual) = (0u32, false, None::<&str>);
        loop {
            let op = vfy::vfy_target(
                plan.resources.len().try_into().unwrap(),
                plan.mutations.len().try_into().unwrap(),
                row,
                mutation,
                actual.is_some(),
                name.as_bytes(),
                actual.unwrap_or_default().as_bytes(),
            )
            .unwrap();
            let sym = match op {
                0 => return None,
                1 => plan.resources[row as usize].name,
                3 => {
                    if !mutation {
                        row = 0;
                        mutation = true;
                    }
                    plan.mutations[row as usize].name
                }
                5 | 7 => return Some(Self::tagged(op - 4, u64::from(row - 1))),
                _ => unreachable!(),
            };
            actual = Some(plan.str(sym));
            row += 1;
        }
    }
    pub fn at_release(self, engine: &impl crate::walk::Inspect, name: &str) -> Self {
        let (tag, i) = self.parts();
        let mut next = vfy::vfy_release(tag, false, false).unwrap();
        if next == 4 {
            next = vfy::vfy_release(tag, true, engine.pending_more(name)).unwrap();
        }
        Self::tagged(next, i)
    }
}
pub fn failure_read(
    engine: &mut CoreEngine,
    target: Target,
    schema: crate::key::Schema,
) -> Result<bool, String> {
    let (tag, i) = target.parts();
    assert_eq!(vfy::vfy_read(tag, 0).unwrap(), 1);
    let snapshot = schema.read(engine);
    let request = vfy::vfy_read(tag, if snapshot.is_ok() { 1 } else { 2 }).unwrap();
    match request {
        2 => engine.failure_read(&snapshot?.visible(), Some(i as usize), None),
        3 => engine.failure_read(&snapshot?.visible(), None, Some(i as usize)),
        4 => Err(snapshot.err().unwrap()),
        _ => unreachable!(),
    }
}
pub fn witness(plan: &Plan, target: Target) -> Option<String> {
    let (tag, i) = target.parts();
    for node in UseViews::new(plan).nodes() {
        let id = node.test_id();
        if vfy::vfy_witness(0, id.is_some(), false, false, false, false).unwrap() == 0 {
            continue;
        }
        for arm in node.arms().iter() {
            let region = plan.region(plan.arm(arm.id).region);
            let request = |step, positive| {
                vfy::vfy_witness(
                    step,
                    true,
                    region.kind == RegionKind::When,
                    region.arms.iter().next() == Some(arm.id),
                    arm.use_id.is_some(),
                    positive,
                )
                .unwrap()
            };
            let mut op = request(1, false);
            loop {
                match op {
                    0 => break,
                    2 => {
                        op = request(
                            2,
                            vfy::vfy_guard(tag, i, plan.code(region.subject)).unwrap(),
                        )
                    }
                    3 => {
                        op = request(
                            3,
                            node.argument_alias_in(region.subject, region.arm)
                                .is_some_and(|(_, code)| {
                                    vfy::vfy_guard(tag, i, plan.code(code)).unwrap()
                                }),
                        )
                    }
                    4 => return id,
                    _ => unreachable!(),
                }
            }
        }
    }
    None
}
