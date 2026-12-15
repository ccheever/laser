type Registration = (String, Option<String>, usize);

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
impl SurfaceJsContext {
    fn remember(&mut self, op: u16, bucket: &str, id: Option<String>, idx: usize) {
        self.keys.push(0);
        let slot = ffi::tui_surface_add(
            &self.session,
            u32::from(op),
            idx.try_into().unwrap(),
            &mut self.keys,
        )
        .unwrap();
        assert_ne!(slot, u32::MAX);
        self.entries.push(Some((bucket.into(), id, slot as usize)));
    }
    fn detach(&mut self, target: u64) -> Vec<Registration> {
        let mut order = vec![0; self.keys.len()];
        let n = ffi::tui_surface_take(&mut self.keys, target, &mut order).unwrap() as usize;
        let (retired, live) = order.split_at(n);
        let mut slots = std::mem::take(&mut self.entries);
        self.entries = live.iter().map(|&i| slots[i as usize].take()).collect();
        self.keys.truncate(live.len());
        retired
            .iter()
            .map(|&i| slots[i as usize].take().unwrap())
            .collect()
    }
}
