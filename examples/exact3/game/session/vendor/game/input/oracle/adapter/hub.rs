use super::*;
pub(crate) fn quantize_checked(v: f32, guard: bool) -> f32 {
    f32::from_bits(k::gi_test_round(v.to_bits(), guard).unwrap())
}
fn player(p: Option<Player>) -> u32 {
    p.map_or(256, |p| p.0.into())
}
fn events(w: &[u32], out: &mut Vec<InputEvent>) {
    let mut i = w[9] as usize;
    for _ in 0..w[16] {
        let at = Tick(read64(&w[i..]));
        let player = Player(w[i + 2] as u8);
        let tag = w[i + 3];
        let kind = if tag == 4 {
            let p = &w[i + 4..i + 17];
            i += 17;
            InputKind::Pointer(Pointer {
                view: p[0],
                phase: [
                    PointerPhase::Down,
                    PointerPhase::Move,
                    PointerPhase::Up,
                    PointerPhase::Cancel,
                ][p[1] as usize],
                position: [p[2] as i32, p[3] as i32],
                view_size: [p[4], p[5]],
                ray: (p[6] != 0).then(|| Ray {
                    origin: std::array::from_fn(|j| p[7 + j] as i32),
                    direction: std::array::from_fn(|j| p[10 + j] as i32),
                }),
            })
        } else {
            let xy = [w[i + 4], w[i + 5]].map(f32::from_bits);
            let next = i + 7 + w[i + 6] as usize;
            let n = string(&w[i + 7..next]);
            i = next;
            match tag {
                1 => InputKind::Pressed(n),
                2 => InputKind::Released(n),
                3 => InputKind::Axis(n, xy),
                _ => unreachable!(),
            }
        };
        out.push(InputEvent { at, player, kind })
    }
    assert_eq!(i, w[10] as usize);
}
fn result(w: &[u32], status: u32) -> Result<(), HubError> {
    let x = w[10] as usize + 2;
    match status {
        0 => Ok(()),
        3 => {
            // A checked Rust addition panics with a static str. Keep K's
            // fixed diagnostic alive so catch_unwind sees that same type.
            static MESSAGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            let msg = MESSAGE.get_or_init(|| rendered(|d| k::gi_overflow_message(d).unwrap()));
            std::panic::panic_any(msg.as_str())
        }
        400 | 401 => {
            #[cfg(any(exact_delivery_refusals, exact_input_delivery_refusals))]
            errors::deliver(w);
            #[cfg(not(any(exact_delivery_refusals, exact_input_delivery_refusals)))]
            panic!("{}", errors::fragment(w, 0))
        }
        410 => Err(HubError::DuplicateConnection(ConnectionId(read64(&w[x..])))),
        411 => Err(HubError::UnknownConnection(ConnectionId(read64(&w[x..])))),
        412 => Err(HubError::OutOfOrder(
            Tick(read64(&w[x..])),
            Tick(read64(&w[x + 4..])),
        )),
        _ => checked(w, status).map_err(HubError::Bindings),
    }
}
#[derive(Debug, Clone)]
pub struct Hub {
    w: Vec<u32>,
    bindings: Bindings,
}
impl Default for Hub {
    fn default() -> Self {
        Self::new(Bindings::new())
    }
}
impl Hub {
    pub fn new(bindings: Bindings) -> Self {
        let mut w = bindings.0.clone();
        assert_eq!(grow(&mut w, |w| k::gi_index(w).unwrap()), 0);
        Self { w, bindings }
    }
    pub fn bindings(&self) -> &Bindings {
        &self.bindings
    }
    pub fn binding_visits(&self) -> usize {
        self.w[13] as usize
    }
    pub fn player_of(&self, id: ConnectionId) -> Option<Player> {
        u8::try_from(k::gi_player_of(&self.w, id.0).unwrap())
            .ok()
            .map(Player)
    }
    pub fn inject_fault(&mut self, f: HubFault) {
        if cfg!(debug_assertions) {
            k::gi_fault(&mut self.w, f as u32 + 1).unwrap();
        }
    }
    fn call(&mut self, f: impl FnMut(&mut [u32]) -> u32) -> Result<(), HubError> {
        k::gi_clear_events(&mut self.w).unwrap();
        let code = grow(&mut self.w, f);
        result(&self.w, code)
    }
    pub fn join(
        &mut self,
        id: ConnectionId,
        d: Device,
        p: Option<Player>,
        t: Tick,
    ) -> Result<(), HubError> {
        self.call(|w| {
            k::gi_join(w, id.0, t.0, player(p), d.kind as u32, d.name.as_bytes()).unwrap()
        })
    }
    fn batch(&self) -> Vec<InputEvent> {
        let mut out = vec![];
        events(&self.w, &mut out);
        out
    }
    pub fn reassign(
        &mut self,
        id: ConnectionId,
        p: Option<Player>,
        t: Tick,
    ) -> Result<Vec<InputEvent>, HubError> {
        self.call(|w| k::gi_lifecycle(w, id.0, t.0, 0, player(p)).unwrap())?;
        Ok(self.batch())
    }
    pub fn leave(&mut self, id: ConnectionId, t: Tick) -> Result<Vec<InputEvent>, HubError> {
        self.call(|w| k::gi_lifecycle(w, id.0, t.0, 1, 256).unwrap())?;
        Ok(self.batch())
    }
    pub fn lost(&mut self, id: ConnectionId, t: Tick) -> Vec<InputEvent> {
        self.call(|w| k::gi_lifecycle(w, id.0, t.0, 2, 256).unwrap())
            .unwrap();
        self.batch()
    }
    pub fn rebind(&mut self, b: Bindings, t: Tick) -> Result<Vec<InputEvent>, HubError> {
        self.call(|w| {
            let mut stage = b.0.clone();
            stage.resize(w.len().max(stage.len()), 0);
            k::gi_rebind(w, &mut stage, t.0).unwrap()
        })?;
        self.bindings = b;
        Ok(self.batch())
    }
    pub fn raw(&mut self, id: ConnectionId, e: RawEvent, t: Tick) -> Vec<InputEvent> {
        let mut out = vec![];
        self.raw_into(id, e, t, &mut out);
        out
    }
    pub fn raw_into(&mut self, id: ConnectionId, e: RawEvent, t: Tick, out: &mut Vec<InputEvent>) {
        let mut s = String::new();
        let mut ptr = [0u32; 13];
        let (tag, a, b) = match e {
            RawEvent::Key { code, down } => {
                s = code;
                (0, down as u32, 0)
            }
            RawEvent::GamepadButton { button, down } => (1, button as u32, down as u32),
            RawEvent::GamepadAxis { axis, value } => (2, axis as u32, value.to_bits()),
            RawEvent::PointerButton { button, down } => (3, button as u32, down as u32),
            RawEvent::Pointer(p) => {
                ptr[..6].copy_from_slice(&[
                    p.view,
                    p.phase as u32,
                    p.position[0] as u32,
                    p.position[1] as u32,
                    p.view_size[0],
                    p.view_size[1],
                ]);
                if let Some(r) = p.ray {
                    ptr[6] = 1;
                    ptr[7..10].copy_from_slice(&r.origin.map(|i| i as u32));
                    ptr[10..].copy_from_slice(&r.direction.map(|i| i as u32));
                }
                (4, 0, 0)
            }
            RawEvent::Motion([x, y]) => (5, x as u32, y as u32),
            RawEvent::Wheel([x, y]) => (6, x as u32, y as u32),
            RawEvent::WheelTravel([x, y]) => (7, x.to_bits(), y.to_bits()),
        };
        self.call(|w| k::gi_raw(w, id.0, t.0, tag, a, b, s.as_bytes(), &ptr).unwrap())
            .unwrap();
        events(&self.w, out)
    }
    pub fn down(&self, id: ConnectionId, c: &Control) -> bool {
        let s = c.as_str().as_bytes();
        let n = if matches!(c, Control::Key(_)) {
            k::gi_key_code(s)
        } else {
            k::gi_control(s)
        }
        .unwrap();
        k::gi_down(&self.w, id.0, n, s).unwrap()
    }
    pub fn axis(&self, id: ConnectionId, a: GamepadAxis) -> f32 {
        f32::from_bits(k::gi_axis(&self.w, id.0, a as u32).unwrap())
    }
    pub fn has_contact(&self, id: ConnectionId, v: u32) -> bool {
        k::gi_has_contact(&self.w, id.0, v).unwrap()
    }
    pub fn holding(&self, t: Tick) -> Vec<InputEvent> {
        let mut w = self.w.clone();
        k::gi_clear_events(&mut w).unwrap();
        assert_eq!(grow(&mut w, |w| k::gi_holding(w, t.0).unwrap()), 0);
        let mut out = vec![];
        events(&w, &mut out);
        out
    }
    pub fn let_go(&mut self, p: Player, n: &str) {
        self.call(|w| k::gi_let_go(w, p.0.into(), n.as_bytes()).unwrap())
            .unwrap()
    }
    pub fn let_go_contact(&mut self, p: Player, v: u32) {
        k::gi_let_go_contact(&mut self.w, p.0.into(), v).unwrap();
    }
    pub fn prompt(&self, p: Player, n: &str) -> Option<Prompt> {
        let r = k::gi_prompt(&self.w, p.0.into(), n.as_bytes()).unwrap();
        if r == u32::MAX {
            return None;
        }
        Some(Prompt {
            kind: device(k::gi_kind(self.w[r as usize + 2]).unwrap()),
            control: rendered(|d| k::gi_label(&self.w, r, d).unwrap()),
        })
    }
}
