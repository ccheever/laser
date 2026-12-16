use draw_k as k;
use exact_plan::{Plan, StrId};
mod columns {
    extern crate alloc;
    include!(env!("CE_DRAW_COLUMNS"));
}

pub(super) struct Resources {
    ledger: std::cell::RefCell<k::ledger::host::Session>,
    #[cfg(test)]
    pub(super) reads: std::cell::Cell<u64>,
    #[cfg(test)]
    pub(super) seed_bypass: bool,
    #[cfg(test)]
    pub(super) seed_resource_reads: bool,
}

impl Resources {
    fn id(&self, name: &str) -> u32 {
        self.ledger.borrow_mut().lookup(0, name.as_bytes()).unwrap()
    }

    pub(super) fn new(plan: &Plan, drawers: &[&str]) -> Self {
        let mut ledger = k::ledger::host::Session::new(1).unwrap();
        ledger.create(0).unwrap();
        let mut pool = Vec::new();
        let ends: Vec<_> = plan
            .strings
            .iter()
            .map(|word| {
                pool.extend_from_slice(word.as_bytes());
                u32::try_from(pool.len()).unwrap()
            })
            .collect();
        assert!(ledger.register(0, &pool, &ends).unwrap());
        let mut owner = Self {
            ledger: std::cell::RefCell::new(ledger),
            #[cfg(test)]
            reads: Default::default(),
            #[cfg(test)]
            seed_bypass: false,
            #[cfg(test)]
            seed_resource_reads: false,
        };
        let roster: Vec<_> = drawers.iter().map(|name| owner.id(name)).collect();
        for row in &plan.surfaces {
            let name = owner.id(plan.str(row.name));
            if !k::ce_requires_draws(&[name], &roster).unwrap() {
                continue;
            }
            let mut t = columns::Tables::new(plan);
            t.codes(row.args.iter().map(|i| plan.surface_arg(i).expr));
            let mut w = vec![0; t.p.len() + plan.code.len()];
            let mut ids = vec![0; plan.strings.len() + 1];
            assert!(draw_deps::cp_surface_resource_reads(
                &t.p, &t.text, &plan.code, &mut w, &mut ids
            )
            .unwrap());
            let names: Vec<_> = ids[1..1 + ids[0] as usize]
                .iter()
                .map(|&id| owner.id(plan.str(StrId(id as u32))))
                .collect();
            assert!(owner.ledger.get_mut().bind(0, name, &names).unwrap());
        }
        owner
    }

    pub(super) fn issued(&mut self, ticket: u64, target: &str) {
        match self
            .ledger
            .get_mut()
            .issue(0, ticket, target.as_bytes())
            .unwrap()
        {
            0 => (),
            5 => panic!("Canvas resource stamps exhausted"),
            _ => panic!("Canvas resource storage exhausted"),
        }
    }

    pub(super) fn settled(&mut self, ticket: u64) {
        self.ledger.get_mut().settle(0, ticket).unwrap();
    }

    pub(super) fn status(&self, drawer: &str) -> (u64, u32) {
        let mut result = [0; 3];
        #[cfg(test)]
        let flags = (self.seed_resource_reads, self.seed_bypass);
        #[cfg(not(test))]
        let flags = (false, false);
        assert!(self
            .ledger
            .borrow_mut()
            .inspect(0, drawer.as_bytes(), flags.0, flags.1, &mut result)
            .unwrap());
        #[cfg(test)]
        self.reads.set(result[2]);
        (result[0], result[1] as u32)
    }

    pub(super) fn drain(&mut self) -> Vec<u32> {
        let ledger = self.ledger.get_mut();
        let n = ledger.drain(0, &mut []).unwrap();
        let mut dst = vec![0; n as usize];
        assert_eq!(ledger.drain(0, &mut dst).unwrap(), n);
        dst
    }
}
