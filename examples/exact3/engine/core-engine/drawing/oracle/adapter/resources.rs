use draw_k as k;
use exact_plan::{Plan, StrId};
use std::cell::RefCell;

type Session = k::ledger::host::Session;
// Stay below the native binding's i32 slice bound. Tiny pages in the
// differential exercise the identical protocol without a multi-GiB fixture.
const PAGE: usize = 64 * 1024 * 1024;

pub(super) struct NamePages {
    pages: Vec<RefCell<Session>>,
    chunks: Option<Box<NamePages>>,
    width: usize,
}

impl NamePages {
    pub(super) fn plan(plan: &Plan) -> Self {
        Self::with_width(plan, PAGE)
    }

    fn with_width(plan: &Plan, width: usize) -> Self {
        let words: Vec<_> = plan.strings.iter().map(str::as_bytes).collect();
        if words.iter().any(|w| w.len() > width) {
            // Fixed-size rank words preserve lexicographic order, including
            // strict prefixes. Rank zero is reserved for an unknown chunk.
            let parts = Self::pages(words.iter().flat_map(|w| w.chunks(width)), 0, width);
            let keys: Vec<_> = words.iter().map(|w| parts.encode(w)).collect();
            let mut out = Self::pages(keys.iter().map(Vec::as_slice), words.len(), width);
            out.chunks = Some(Box::new(parts));
            out
        } else {
            Self::pages(words.into_iter(), plan.strings.len(), width)
        }
    }

    fn pages<'a>(words: impl Iterator<Item = &'a [u8]>, count: usize, width: usize) -> Self {
        let mut pages = Vec::new();
        let mut bytes = Vec::new();
        let mut ends = Vec::new();
        let mut total = u32::try_from(count).unwrap();
        let mut flush = |pool: &[u8], offsets: &[u32]| {
            let mut page = Session::new(1).unwrap();
            page.create(0).unwrap();
            assert!(page.register(0, pool, offsets, total).unwrap());
            pages.push(RefCell::new(page));
            total = 0;
        };
        for word in words {
            if !ends.is_empty() && (bytes.len() + word.len() > width || ends.len() >= width / 4) {
                flush(&bytes, &ends);
                bytes.clear();
                ends.clear();
            }
            bytes.extend_from_slice(word);
            ends.push(u32::try_from(bytes.len()).unwrap());
        }
        flush(&bytes, &ends);
        Self {
            pages,
            chunks: None,
            width,
        }
    }

    fn locate(&self, word: &[u8]) -> u32 {
        let mut prior = 0;
        for (i, page) in self.pages.iter().enumerate() {
            prior = page
                .borrow_mut()
                .lookup(0, word, prior, i + 1 == self.pages.len())
                .unwrap();
        }
        u32::try_from(prior).unwrap()
    }

    fn encode(&self, word: &[u8]) -> Vec<u8> {
        word.chunks(self.width)
            .flat_map(|part| self.locate(part).to_be_bytes())
            .collect()
    }

    pub(super) fn rank(&self, word: &str) -> u32 {
        match &self.chunks {
            Some(parts) => self.locate(&parts.encode(word.as_bytes())),
            // No stored name exceeds width in this case.
            None => self.locate(&word.as_bytes()[..word.len().min(self.width + 1)]),
        }
    }
}

// Project just the columns cp_surface_resource_reads borrows. The only
// text operations there are ordering and equality, so transmit K ranks.
fn columns(plan: &Plan, names: &NamePages) -> (Vec<u32>, Vec<u8>) {
    let mut p = vec![0; 64];
    let mut text = Vec::new();
    p[0] = p.len() as u32;
    for s in &plan.strings {
        p.extend([text.len() as u32, 4]);
        text.extend_from_slice(&names.rank(s).to_be_bytes());
    }
    p[1] = p.len() as u32;
    for d in plan.derives.iter() {
        p.extend([
            d.body.offset,
            d.body.len,
            d.owner.map_or(u32::MAX, |v| v.0),
            d.unsettled as u32,
            d.ty.0,
        ]);
    }
    p[2] = p.len() as u32;
    p[8] = p.len() as u32;
    for r in plan.resources.iter() {
        p.extend([
            r.name.0,
            r.source.0,
            r.reader as u32,
            r.each.start,
            r.each.len,
            r.args.start,
            r.args.len,
            r.gate.start,
            r.gate.len,
        ]);
    }
    p[9] = p.len() as u32;
    p[27] = p.len() as u32;
    (p, text)
}

pub(super) struct Resources {
    names: NamePages,
    #[cfg(test)]
    pub(super) reads: std::cell::Cell<u64>,
    #[cfg(test)]
    pub(super) seed_bypass: bool,
    #[cfg(test)]
    pub(super) seed_resource_reads: bool,
}

impl Resources {
    fn id(&self, name: &str) -> u32 {
        self.names.rank(name)
    }

    pub(super) fn new(plan: &Plan, drawers: &[&str]) -> Self {
        Self::with_width(plan, drawers, PAGE)
    }

    pub(super) fn with_width(plan: &Plan, drawers: &[&str], width: usize) -> Self {
        let mut owner = Self {
            names: NamePages::with_width(plan, width),
            #[cfg(test)]
            reads: Default::default(),
            #[cfg(test)]
            seed_bypass: false,
            #[cfg(test)]
            seed_resource_reads: false,
        };
        let roster: Vec<_> = drawers.iter().map(|name| owner.id(name)).collect();
        let mut table = None;
        for row in &plan.surfaces {
            let name = owner.id(plan.str(row.name));
            if !k::ce_requires_draws(&[name], &roster).unwrap() {
                continue;
            }
            let (p, text) = table.get_or_insert_with(|| columns(plan, &owner.names));
            p.truncate(p[27] as usize);
            for id in row.args.iter() {
                let c = plan.surface_arg(id).expr;
                p.extend([c.offset, c.len]);
            }
            let mut w = vec![0; p.len() + plan.code.len()];
            let mut ids = vec![0; plan.strings.len() + 1];
            assert!(
                draw_deps::cp_surface_resource_reads(p, text, &plan.code, &mut w, &mut ids)
                    .unwrap()
            );
            let names: Vec<_> = ids[1..1 + ids[0] as usize]
                .iter()
                .map(|&id| owner.id(plan.str(StrId(id as u32))))
                .collect();
            assert!(owner.names.pages[0]
                .get_mut()
                .bind(0, name, &names)
                .unwrap());
        }
        owner
    }

    pub(super) fn issued(&mut self, ticket: u64, target: &str) {
        let rank = self.id(target);
        match self.names.pages[0]
            .get_mut()
            .issue(0, ticket, rank)
            .unwrap()
        {
            0 => (),
            5 => panic!("Canvas resource stamps exhausted"),
            _ => panic!("Canvas resource storage exhausted"),
        }
    }

    pub(super) fn settled(&mut self, ticket: u64) {
        self.names.pages[0].get_mut().settle(0, ticket).unwrap();
    }

    pub(super) fn status(&self, drawer: &str) -> (u64, u32) {
        let mut result = [0; 3];
        #[cfg(test)]
        let flags = (self.seed_resource_reads, self.seed_bypass);
        #[cfg(not(test))]
        let flags = (false, false);
        let rank = self.id(drawer);
        assert!(self.names.pages[0]
            .borrow_mut()
            .inspect(0, rank, flags.0, flags.1, &mut result)
            .unwrap());
        #[cfg(test)]
        self.reads.set(result[2]);
        (result[0], result[1] as u32)
    }

    pub(super) fn drain(&mut self) -> Vec<u32> {
        let ledger = self.names.pages[0].get_mut();
        let n = ledger.drain(0, &mut []).unwrap();
        let mut dst = vec![0; n as usize];
        assert_eq!(ledger.drain(0, &mut dst).unwrap(), n);
        dst
    }
}
