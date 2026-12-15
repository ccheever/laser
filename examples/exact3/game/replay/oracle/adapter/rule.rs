impl Policy {
    pub fn claim<G: Game>(pause: Option<&str>) -> Policy {
        let pause = pause.map(|name| {
            let mut labels = exact_game_data::Writer::new();
            let record = if let Shape::Record(record) = G::Args::shape() {
                for f in &record.fields {
                    labels.str(f.name);
                    labels.bool(f.shape == Shape::Bool);
                }
                true
            } else {
                false
            };
            let selected = grbindings::ffi::gr_claim_select(record, name.as_bytes(), labels.as_bytes()).unwrap();
            let at = u32::try_from(selected)
                .unwrap_or_else(|_|panic!("a game with a pause field has a record of arguments"));
            assert_ne!(
                at,
                u32::MAX,
                "name the `bool` field of `Args` the game registers as its pause"
            );
            at
        });
        Policy::Claim { pause }
    }
}

pub(crate) struct Rule {
    pub(crate) policy: Policy,
    state: grbindings::ffi::GrRule,
    args: Vec<u8>,
    shape: Vec<u8>,
    pub(crate) newer: Option<(exact_game_core::Tick, Vec<u8>)>,
}
impl Rule {
    pub(crate) fn new(policy: Policy, args: Vec<u8>, shape: Shape) -> Rule {
        let (tag, index, every) = match policy {
            Policy::History => (1, None, 0),
            Policy::Claim { pause } => (2, pause, 0),
            Policy::Rolling { every } => (3, None, every),
        };
        let state =
            grbindings::ffi::gr_rule_new(tag, index.unwrap_or(u32::MAX), every, grbindings::width(args.len()))
                .unwrap();
        let mut w = exact_game_data::Writer::new();
        shape.encode(&mut w);
        Rule {
            policy,
            state,
            args,
            shape: w.into_bytes(),
            newer: None,
        }
    }
    pub(crate) fn check(
        &mut self,
        e: &InputEvent,
        tick: u64,
        note: bool,
        seed: bool,
    ) -> Result<(), Error> {
        use grbindings::ffi::*;
        let (kind, now): (_, &[u8]) = match &e.kind {
            InputKind::Content { .. } => (6, &[]),
            InputKind::Arguments(bytes) => (4, bytes),
            _ => (0, &[]),
        };
        let mut nodes = vec![0; self.shape.len() * 8];
        self.state = gr_rule_check(
            &self.state,
            kind,
            note,
            seed,
            &self.shape,
            &self.args,
            now,
            &mut nodes,
        )
        .unwrap();
        if self.state.store != 0 {
            self.args.resize(self.state.args as usize, 0);
            assert_eq!(gr_rule_store(&mut self.args, now).unwrap(), self.state.args);
        }
        match self.state.code {
            512 => Err(refusal::claim_content(tick)),
            513 => Err(refusal::claim_arguments(tick)),
            0 => Ok(()),
            _ => unreachable!(),
        }
    }
}
