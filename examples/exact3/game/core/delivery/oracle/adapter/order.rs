impl Outbox {
    pub fn order(&self, confirmed: u64, through: u64, policy: Policy) -> (gc::GcDeliveryPlan, Vec<u64>) {
        let image = self.image();
        let mode = match policy {
            Policy::Live => 0,
            Policy::Staged => 1,
            Policy::Replay => 2,
        };
        let mut order = Vec::new();
        loop {
            let plan = gc::gc_delivery_plan(
                &image.s,
                &image.m.data,
                &image.c.data,
                &image.m.rows,
                &image.c.rows,
                confirmed,
                through,
                mode,
                &mut order,
            )
            .unwrap();
            if plan.full == 0 {
                assert_eq!(plan.written as usize, order.len());
                return (plan, order);
            }
            assert_eq!(plan.full, 1);
            order.resize(usize::try_from(plan.required).unwrap(), 0);
        }
    }
}

pub(crate) fn project(order: Vec<u64>, messages: Vec<Message>, cues: Vec<Cue>) -> Vec<Outbound> {
    let mut messages: Vec<_> = messages.into_iter().map(Some).collect();
    let mut cues: Vec<_> = cues.into_iter().map(Some).collect();
    order
        .into_iter()
        .map(|item| {
            let i = usize::try_from(item & u64::from(u32::MAX)).unwrap();
            match item >> 32 {
                0 => Outbound::Message(messages[i].take().unwrap()),
                1 => Outbound::Cue(cues[i].take().unwrap()),
                2 => Outbound::Replayed(cues[i].take().unwrap()),
                _ => unreachable!(),
            }
        })
        .collect()
}
