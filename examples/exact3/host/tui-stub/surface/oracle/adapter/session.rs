fn surface_step(state: &mut [u64; 2], op: u16, x: u64, y: u64) -> u32 {
    let code = ffi::tui_surface_step(state, u32::from(op), x, y).unwrap();
    assert_ne!(code, u32::MAX);
    code
}
fn surface_name(code: u32) -> String {
    let mut dst = [0; 64];
    let len = ffi::tui_surface_label(code, &mut dst).unwrap() as usize;
    std::str::from_utf8(&dst[..len]).unwrap().into()
}
fn surface_accept(vm: &mut Vm, state: &mut [u64; 2], op: u16, x: u64) -> Result<u32, JsValue> {
    let code = surface_step(state, op, x, 0);
    if code >= 10 {
        return Err(make_err(vm, &surface_name(code)));
    }
    Ok(code)
}

// Temporary VM deletion batch. No rows survive a call.
struct Listeners {
    descriptors: Vec<u64>,
    spans: Vec<u64>,
    names: Vec<u8>,
}
impl Listeners {
    fn select(&self, order: &[u32]) -> Self {
        let mut out = Self {
            descriptors: vec![0; order.len()],
            spans: vec![0; order.len()],
            names: vec![0; self.names.len()],
        };
        let n = ffi::tui_surface_select(
            order,
            &self.descriptors,
            &self.spans,
            &self.names,
            &mut out.descriptors,
            &mut out.spans,
            &mut out.names,
        )
        .unwrap();
        assert_ne!(n, u64::MAX);
        out.names.truncate(n as usize);
        out
    }
    fn iter(&self) -> impl Iterator<Item = (String, Option<&str>, usize)> {
        self.descriptors
            .iter()
            .zip(&self.spans)
            .map(|(&word, &span)| {
                let code = (word >> 32) as u32;
                let at = (span >> 32) as usize;
                let id = (code != 2).then(|| {
                    std::str::from_utf8(&self.names[at..at + span as u32 as usize]).unwrap()
                });
                (surface_name(code), id, word as u32 as usize)
            })
    }
}

fn surface_session() -> registry::host::Session {
    let mut r = registry::host::Session::new(1).unwrap();
    r.create(0).unwrap();
    r
}
fn new_registry(listeners: usize, methods: usize, unsub: usize) -> registry::host::Session {
    let mut r = surface_session();
    assert!(
        r.install(
            0,
            listeners.try_into().unwrap(),
            methods.try_into().unwrap(),
            unsub.try_into().unwrap()
        )
        .unwrap()
    );
    r
}

impl SurfaceJsContext {
    fn snapshot(&mut self) -> [u64; 7] {
        let mut result = [0; 7];
        assert!(self.registry.snapshot(0, &mut result).unwrap());
        result
    }
    fn remember(&mut self, op: u16, id: &str, idx: usize) {
        let state = self.snapshot();
        let mut pos = 0;
        loop {
            let end = id.floor_char_boundary(id.len().min(pos + PAGE));
            let page = self.pages.last_mut();
            let full = page.is_none_or(|p| {
                let s = p.snapshot();
                p.fragment || id.len() > PAGE || s[5] >= 1024 || s[6] as usize + id.len() > PAGE
            });
            if full {
                let registry =
                    new_registry(state[2] as usize, state[3] as usize, state[4] as usize);
                self.pages.push(ListenerPage {
                    registry,
                    fragment: id.len() > PAGE,
                    continues: pos != 0,
                });
            }
            let p = self.pages.last_mut().unwrap();
            assert!(p.registry.publish(0, state[0], state[1]).unwrap());
            p.append(op, &id[pos..end], idx);
            if end == id.len() {
                break;
            }
            pos = end;
        }
    }

    fn detach(&mut self, target: u64) -> Vec<(String, Option<String>, usize)> {
        let mut out: Vec<(String, Option<String>, usize)> = Vec::new();
        self.pages.retain_mut(|p| {
            let batch = p.detach(target);
            for (bucket, key, index) in batch.iter() {
                if p.continues {
                    out.last_mut()
                        .unwrap()
                        .1
                        .as_mut()
                        .unwrap()
                        .push_str(key.unwrap());
                } else {
                    out.push((bucket, key.map(str::to_owned), index));
                }
            }
            p.snapshot()[5] != 0
        });
        out
    }
}

struct ListenerPage {
    registry: registry::host::Session,
    fragment: bool,
    continues: bool,
}
impl ListenerPage {
    fn snapshot(&mut self) -> [u64; 7] {
        let mut state = [0; 7];
        assert!(self.registry.snapshot(0, &mut state).unwrap());
        state
    }
    fn append(&mut self, op: u16, id: &str, idx: usize) {
        let mut key = [0];
        let slot = ffi::tui_surface_add(
            &self.snapshot(),
            op.into(),
            idx.try_into().unwrap(),
            &mut key,
        )
        .unwrap();
        assert_ne!(slot, u32::MAX);
        let (mut desc, mut span, mut bytes) = ([0], [0], vec![0; id.len()]);
        assert!(
            ffi::tui_surface_store(
                op.into(),
                slot,
                id.as_bytes(),
                &mut desc,
                &mut span,
                &mut bytes
            )
            .unwrap()
        );
        assert!(
            self.registry
                .append(0, key[0], desc[0], span[0], &bytes)
                .unwrap()
        );
    }
    fn detach(&mut self, target: u64) -> Listeners {
        let state = self.snapshot();
        let n = state[5] as usize;
        let mut order = vec![0; n];
        let mut keys = vec![0; n];
        let mut batch = Listeners {
            descriptors: vec![0; n],
            spans: vec![0; n],
            names: vec![0; state[6] as usize],
        };
        assert!(
            self.registry
                .project(
                    0,
                    &mut keys,
                    &mut batch.descriptors,
                    &mut batch.spans,
                    &mut batch.names
                )
                .unwrap()
        );
        let cut = ffi::tui_surface_take(&mut keys, target, &mut order).unwrap() as usize;
        let (retired, live) = order.split_at(cut);
        let doomed = batch.select(retired);
        assert!(self.registry.retain(0, live).unwrap());
        doomed
    }
}

fn surface_wake(action: u32) -> bool {
    SURFACE_CTX.with(|c| {
        c.borrow_mut()
            .as_mut()
            .is_some_and(|ctx| ctx.registry.wake(0, action).unwrap() == 2)
    })
}

fn surface_property(group: u32, slot: u16, target: usize) -> u32 {
    SURFACE_CTX.with(|c| {
        c.borrow_mut()
            .as_mut()
            .unwrap()
            .registry
            .property(0, group, slot.into(), target.try_into().unwrap())
            .unwrap()
    })
}
