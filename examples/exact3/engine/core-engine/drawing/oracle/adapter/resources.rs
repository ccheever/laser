use draw_k as k;
use exact_plan::{Plan, StrId};
mod columns {
    extern crate alloc;
    include!(env!("CE_DRAW_COLUMNS"));
}

pub(super) struct Resources {
    pool: Vec<String>,
    edges: Vec<u32>,
    book: Vec<u64>,
    tickets: Vec<u64>,
}

impl Resources {
    fn id(&self, name: &str) -> u32 {
        self.pool.binary_search_by(|s| s.as_str().cmp(name))
            .map_or(0, |i| u32::try_from(i + 1).unwrap())
    }

    pub(super) fn new(plan: &Plan, drawers: &[&str]) -> Self {
        let mut pool: Vec<_> = plan.strings.iter().map(|s| s.to_string()).collect();
        pool.sort();
        pool.dedup();
        let mut owner = Self {
            book: vec![0; 1 + pool.len() * 3],
            tickets: vec![],
            edges: vec![0],
            pool,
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
            assert!(draw_deps::cp_surface_resource_reads(&t.p,&t.text,&plan.code,&mut w,&mut ids).unwrap());
            let names: Vec<_> = ids[1..1+ids[0] as usize].iter()
                .map(|&id| owner.id(plan.str(StrId(id as u32)))).collect();
            loop {
                match k::ce_drawing_reads(&mut owner.edges,name,&names).unwrap() {
                    0 => break,
                    1 => owner.edges.resize(owner.edges.len() + 2 * names.len().max(1),0),
                    _ => panic!("invalid Canvas read loan"),
                }
            }
        }
        owner
    }

    pub(super) fn issued(&mut self, ticket: u64, target: &str) {
        let name = self.id(target);
        loop {
            match k::ce_draw_issue(&self.edges,&mut self.book,&mut self.tickets,ticket,name).unwrap() {
                0 => return,
                1 => self.tickets.resize(self.tickets.len()*2 + 2,0),
                5 => panic!("Canvas resource stamps exhausted"),
                _ => panic!("invalid Canvas resource loan"),
            }
        }
    }

    pub(super) fn settled(&mut self, ticket: u64) {
        assert_eq!(k::ce_draw_settle(&mut self.book,&mut self.tickets,ticket).unwrap(),0);
    }

    pub(super) fn status(&self, drawer: &str) -> (u64,Option<&str>) {
        let mut result = [0;3];
        assert_eq!(k::ce_drawing_status(&self.edges,&self.book,self.id(drawer),&mut result).unwrap(),0);
        (result[0],result[1].checked_sub(1).map(|id|self.pool[id as usize].as_str()))
    }

    pub(super) fn drain(&mut self) -> Vec<String> {
        let mut dst = vec![0; self.pool.len()];
        let n = k::ce_drawing_wakes(&mut self.book,&mut dst).unwrap();
        dst[..n as usize].iter().map(|&id|self.pool[id as usize - 1].clone()).collect()
    }
}
