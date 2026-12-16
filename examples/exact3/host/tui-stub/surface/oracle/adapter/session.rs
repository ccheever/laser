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

#[derive(Default)]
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

impl SurfaceJsContext {
    fn remember(&mut self, op: u16, id: &str, idx: usize) {
        self.keys.push(0);
        let slot = ffi::tui_surface_add(
            &self.session,
            u32::from(op),
            idx.try_into().unwrap(),
            &mut self.keys,
        )
        .unwrap();
        assert_ne!(slot, u32::MAX);
        let rows = &mut self.entries;
        rows.descriptors.push(0);
        rows.spans.push(0);
        rows.names.resize(rows.names.len() + id.len(), 0);
        assert!(
            ffi::tui_surface_store(
                u32::from(op),
                slot,
                id.as_bytes(),
                &mut rows.descriptors,
                &mut rows.spans,
                &mut rows.names
            )
            .unwrap()
        );
    }
    fn detach(&mut self, target: u64) -> Listeners {
        let mut order = vec![0; self.keys.len()];
        let n = ffi::tui_surface_take(&mut self.keys, target, &mut order).unwrap() as usize;
        let (retired, live) = order.split_at(n);
        let doomed = self.entries.select(retired);
        self.entries = self.entries.select(live);
        self.keys.truncate(live.len());
        doomed
    }
}
