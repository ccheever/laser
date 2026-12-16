use exact_game_core::data::PackKey;
use std::cell::Cell;

// The K state chooses stable, one-based slots. No foreign reference
// crosses the ABI, including during reentrant producer registrations.
struct Capture {
    shelf: Rc<dyn Any>,
    ready: Box<dyn Fn() -> bool>,
}
struct Scopes {
    tree: Cell<k::GDTree>,
    nodes: Vec<u64>,
    pool: k::RcShelfPool,
    links: Vec<k::RcShelfLink>,
    calls: Vec<Option<Capture>>,
}
impl Default for Scopes {
    fn default() -> Self {
        Self {
            tree: Cell::new(k::rc_index_new().unwrap()),
            nodes: Vec::new(),
            pool: Default::default(),
            links: Vec::new(),
            calls: Vec::new(),
        }
    }
}
impl Scopes {
    fn len(&self) -> usize {
        self.tree.get().len as usize
    }
    fn first(&self, scope: Scope, scan: bool) -> u32 {
        let t =
            k::rc_shelf_find(&self.tree.get(), &self.nodes, ScopeKey(scope).pack(), scan).unwrap();
        self.tree.set(t);
        t.old as u32
    }
    fn heads(&self) -> Vec<u32> {
        let mut heads = vec![0; self.len()];
        assert!(k::rc_shelf_walk(&self.tree.get(), &self.nodes, &mut heads).unwrap());
        heads
    }
    fn pending(&self, producer: u32) -> Vec<Scope> {
        let mut keys = vec![0; self.pool.used as usize];
        let n = k::rc_renderer_pending_scopes(
            &self.tree.get(),
            &self.nodes,
            &self.links,
            producer,
            &mut keys,
        )
        .unwrap();
        keys[..n as usize]
            .iter()
            .map(|key| ScopeKey::unpack(*key).0)
            .collect()
    }
    fn push(&mut self, wait: Waiting) {
        let tree = self.tree.get();
        let grant = k::rc_index_need(&tree).unwrap();
        assert_ne!(grant, u64::MAX);
        self.nodes.resize((grant >> 32) as usize, 0);
        let slots = u32::try_from(k::rc_shelf_slots(self.pool).unwrap()).unwrap() as usize;
        self.links.resize(slots, Default::default());
        self.calls.resize_with(slots, || None);
        let t = k::rc_records_wait_for_ready(
            &tree,
            &mut self.nodes,
            &mut self.pool,
            &mut self.links,
            ScopeKey(wait.scope).pack(),
            wait.owner,
        )
        .unwrap();
        assert_eq!(t.code, 0);
        self.tree.set(t);
        self.calls[t.old as usize - 1] = Some(Capture {
            shelf: wait.shelf,
            ready: wait.ready,
        });
    }
    fn get(&self, id: u32) -> &Capture {
        self.calls[id as usize - 1].as_ref().unwrap()
    }
    fn request(&self, id: u32) -> k::RcShelfCursor {
        k::rc_shelf_request(&self.links, id).unwrap()
    }
    fn resume(&mut self, cursor: &mut k::RcShelfCursor, owners: &mut [u32], action: u32) {
        let t = k::rc_shelf_resume(
            &self.tree.get(),
            &mut self.nodes,
            &mut self.pool,
            &mut self.links,
            cursor,
            owners,
            action,
        )
        .unwrap();
        assert_eq!(t.code, 0);
        self.tree.set(t);
        if cursor.release != 0 {
            self.calls[cursor.release as usize - 1] = None;
        }
    }
}
#[cfg(all(test, debug_assertions))]
impl Scopes {
    fn reset_comparisons(&self) {
        let mut t = self.tree.get();
        t.comparisons = 0;
        self.tree.set(t);
    }
    fn reset_visited(&self) {
        let mut t = self.tree.get();
        t.visited = 0;
        self.tree.set(t);
    }
    fn comparisons(&self) -> u64 {
        self.tree.get().comparisons
    }
    fn visited(&self) -> u64 {
        self.tree.get().visited
    }
}
impl Waits for Shelves {
    fn pending(&self, producer: u32) -> Vec<Scope> {
        self.scopes.pending(producer)
    }
    fn retire(mut self: Box<Self>, scope: Scope) -> Option<Box<dyn Waits>> {
        if self.forget(None, scope, None) {
            None
        } else {
            Some(self)
        }
    }
    fn contains(&self, owner: u32, scope: Scope, shelf: &Rc<dyn Any>) -> bool {
        let mut id = self.scopes.first(scope, self.scan_is(1));
        if id != 0 {
            self.inspect();
        }
        while id != 0 {
            let row = self.scopes.request(id);
            let wait = self.scopes.get(id);
            if k::rc_wait_matches(
                owner,
                row.owner,
                false,
                false,
                Rc::ptr_eq(&wait.shelf, shelf),
            )
            .unwrap()
            {
                return true;
            }
            id = row.next;
        }
        false
    }
    fn push(&mut self, wait: Waiting) {
        self.inspect();
        self.scopes.push(wait);
    }
    fn forget(&mut self, owner: Option<u32>, scope: Scope, shelf: Option<&Rc<dyn Any>>) -> bool {
        let id = self.scopes.first(scope, self.scan_is(2));
        self.inspect();
        if id != 0 {
            let mut row = self.scopes.request(id);
            while row.id != 0 {
                let wait = self.scopes.get(row.id);
                let cancel = k::rc_wait_matches(
                    owner.unwrap_or_default(),
                    row.owner,
                    owner.is_none(),
                    shelf.is_none(),
                    shelf.is_some_and(|s| Rc::ptr_eq(&wait.shelf, s)),
                )
                .unwrap();
                self.scopes.resume(&mut row, &mut [], u32::from(!cancel));
            }
        }
        self.scopes.len() == 0
    }
    #[cfg(debug_assertions)]
    fn ready(&self) -> bool {
        for mut id in self.scopes.heads() {
            while id != 0 {
                if (self.scopes.get(id).ready)() {
                    return true;
                }
                id = self.scopes.request(id).next;
            }
        }
        false
    }
    fn sync(mut self: Box<Self>, renderer: &mut Renderer) {
        let mut ready = vec![0; self.scopes.pool.used as usize];
        for id in self.scopes.heads() {
            let mut row = self.scopes.request(id);
            let scope = ScopeKey::unpack(row.scope).0;
            while row.id != 0 {
                let wait = self.scopes.get(row.id);
                #[cfg(debug_assertions)]
                {
                    renderer.arrival_work[1] += 1;
                }
                let active = (wait.ready)();
                #[cfg(debug_assertions)]
                let (own, last) = (
                    renderer.fault(crate::RenderFault::ArrivalOwnProducerOnly),
                    renderer.last_picture_writer == Some(row.owner),
                );
                #[cfg(not(debug_assertions))]
                let (own, last) = (false, false);
                let code = k::rc_wait_action(
                    active,
                    own,
                    last,
                    renderer.fault(crate::RenderFault::ArrivalWaitRetained),
                )
                .unwrap();
                self.scopes.resume(&mut row, &mut ready, code);
            }
            let n = k::rc_wait_drain(&mut ready, row.count).unwrap() as usize;
            for &owner in &ready[..n] {
                // DISPATCH
            }
        }
        if let Some(waits) = &mut renderer.waiting {
            for mut id in self.scopes.heads() {
                while id != 0 {
                    let row = self.scopes.request(id);
                    let capture = self.scopes.calls[id as usize - 1].take().unwrap();
                    let scope = ScopeKey::unpack(row.scope).0;
                    if !waits.contains(row.owner, scope, &capture.shelf) {
                        waits.push(Waiting {
                            owner: row.owner,
                            scope,
                            shelf: capture.shelf,
                            ready: capture.ready,
                        });
                    }
                    id = row.next;
                }
            }
        } else if self.scopes.len() != 0 {
            renderer.waiting = Some(self);
        }
    }
}
impl Shelves {
    #[cfg(all(test, debug_assertions))]
    fn scan_is(&self, seed: u8) -> bool {
        self.scan == seed
    }
    #[cfg(not(all(test, debug_assertions)))]
    fn scan_is(&self, _: u8) -> bool {
        false
    }
}
