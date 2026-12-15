fn entity(e: Entity) -> u64 {
    (u64::from(e.index) << 32) | u64::from(e.generation)
}
fn unpack(v: u64) -> Entity {
    Entity {
        index: (v >> 32) as u32,
        generation: v as u32,
    }
}
impl Input<'_> {
    fn handle(&self, row: u32) -> u64 {
        let tag = match self {
            Self::TileSource(_) => 0,
            Self::HeightSource(_) => 1,
            Self::Tiles { .. } => 2,
            Self::Heights { .. } => 3,
        };
        k::ps_handle(tag, row).unwrap()
    }
    fn tag(&self) -> u32 {
        k::ps_tag(self.handle(0)).unwrap()
    }
}
impl Refusal {
    // The payload table is a pair of disjoint, single-call loans.
    fn foreign(source: Option<SourceError>, solver: Option<StepError>) -> Self {
        let mut fields = [0; 3];
        let index = u32::from(solver.is_some());
        match k::ps_failure(index, index, 0, 0, &mut fields).unwrap() {
            1 => Self::Source([source, None][fields[2] as usize].unwrap()),
            2 => Self::Physics([None, solver][fields[2] as usize].unwrap()),
            _ => unreachable!(),
        }
    }
    #[doc(hidden)]
    pub fn local(tag: u32, owner: Entity, body: Option<Entity>, reason: &'static str) -> Self {
        let mut fields = [0; 3];
        let tag =
            k::ps_failure(tag, 0, entity(owner), body.map_or(0, entity), &mut fields).unwrap();
        let owner = unpack(fields[0]);
        match tag {
            3 => Self::Binding {
                owner,
                reason: [reason][fields[2] as usize],
            },
            4 => Self::Domain { owner },
            5 => Self::PatchSlots { owner },
            6 => Self::Embedded {
                owner,
                body: unpack(fields[1]),
            },
            _ => unreachable!(),
        }
    }
}
