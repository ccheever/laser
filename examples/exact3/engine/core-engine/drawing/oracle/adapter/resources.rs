use draw_k as k;
use exact_plan::{Plan, StrId};
mod columns {
    extern crate alloc;
    include!(env!("CE_DRAW_COLUMNS"));
}

pub(super) struct Resources {
    pool: Vec<u8>,
    ends: Vec<u32>,
    order: Vec<u32>,
    edges: Vec<u32>,
    book: Vec<u64>,
    tickets: Vec<u64>,
    #[cfg(test)]
    pub(super) reads: std::cell::Cell<u64>,
    #[cfg(test)]
    pub(super) seed_bypass: bool,
    #[cfg(test)]
    pub(super) seed_resource_reads: bool,
}

fn grant(n: u32) -> usize {
    std::num::NonZeroU32::new(n)
        .expect("Canvas table exhausted")
        .get() as usize
}

impl Resources {
    fn id(&self, name: &str) -> u32 {
        k::ce_drawing_name(&self.pool, &self.ends, &self.order, name.as_bytes()).unwrap()
    }

    pub(super) fn new(plan: &Plan, drawers: &[&str]) -> Self {
        let mut pool = Vec::new();
        let mut ends = vec![0];
        for name in plan.strings.iter() {
            pool.extend_from_slice(name.as_bytes());
            ends.push(u32::try_from(pool.len()).unwrap());
        }
        let mut order = vec![0; ends.len()];
        assert_eq!(k::ce_drawing_names(&pool, &ends, &mut order).unwrap(), 0);
        let mut owner = Self {
            book: vec![0; grant(k::ce_drawing_book_size(order[0]).unwrap())],
            tickets: vec![],
            #[cfg(test)]
            reads: Default::default(),
            #[cfg(test)]
            seed_bypass: false,
            #[cfg(test)]
            seed_resource_reads: false,
            edges: vec![0],
            pool,
            ends,
            order,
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
            loop {
                match k::ce_drawing_reads(&mut owner.edges, name, &names).unwrap() {
                    0 => break,
                    1 => owner.edges.resize(
                        grant(
                            k::ce_drawing_edge_size(
                                owner.edges.len().try_into().unwrap(),
                                names.len().try_into().unwrap(),
                            )
                            .unwrap(),
                        ),
                        0,
                    ),
                    _ => panic!("invalid Canvas read loan"),
                }
            }
        }
        owner
    }

    pub(super) fn issued(&mut self, ticket: u64, target: &str) {
        let name = self.id(target);
        loop {
            match k::ce_draw_issue(&self.edges, &mut self.book, &mut self.tickets, ticket, name)
                .unwrap()
            {
                0 => return,
                1 => self.tickets.resize(
                    grant(
                        k::ce_drawing_ticket_size(self.tickets.len().try_into().unwrap()).unwrap(),
                    ),
                    0,
                ),
                5 => panic!("Canvas resource stamps exhausted"),
                _ => panic!("invalid Canvas resource loan"),
            }
        }
    }

    pub(super) fn settled(&mut self, ticket: u64) {
        assert_eq!(
            k::ce_draw_settle(&mut self.book, &mut self.tickets, ticket).unwrap(),
            0
        );
    }

    pub(super) fn status(&self, drawer: &str) -> (u64, u32) {
        let mut result = [0; 3];
        #[cfg(test)]
        {
            assert_eq!(
                k::ce_drawing_probe(
                    &self.edges,
                    &self.book,
                    self.id(drawer),
                    self.seed_resource_reads,
                    self.seed_bypass,
                    self.reads.get(),
                    &mut result
                )
                .unwrap(),
                0
            );
            self.reads.set(result[2]);
        }
        #[cfg(not(test))]
        assert_eq!(
            k::ce_drawing_status(&self.edges, &self.book, self.id(drawer), &mut result).unwrap(),
            0
        );
        (result[0], result[1] as u32)
    }

    pub(super) fn drain(&mut self) -> Vec<u32> {
        let mut dst = vec![0; self.order[0] as usize];
        let n = k::ce_drawing_wakes(&mut self.book, &mut dst).unwrap();
        dst.truncate(n as usize);
        dst
    }
}
