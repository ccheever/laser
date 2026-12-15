use crate::ffi;
impl Sum {
    fn merge(&mut self, other: &Sum, f: f64, op: u32) {
        let src = other.values();
        let n = self.spare(5 * src.len());
        let len = ffi::gs_merge_source(&mut self.terms, n, src, f, op).unwrap();
        assert_ne!(len, 0);
        self.terms.truncate(len as usize)
    }
}
#[derive(Default)]
struct Sources {
    keys: Vec<f64>,
    rows: Vec<[Sum; 2]>,
}
impl Sources {
    fn add(&mut self, f: [f64; 2], delta: [f64; 2]) {
        let n = self.rows.len();
        self.keys.resize(2 * n + 2, 0.);
        let id =
            ffi::gs_source(&mut self.keys, n.try_into().unwrap(), f[0], f[1]).unwrap() as usize;
        if id > n {
            self.rows.resize_with(id, Default::default);
        }
        for (part, value) in self.rows[id - 1].iter_mut().zip(delta) {
            part.add(value);
        }
    }
    fn borrow(&self, index: u32, into: &mut [Sum; 2], op: u32) {
        let idx = index as usize;
        for (j, dst) in into.iter_mut().enumerate() {
            dst.merge(&self.rows[idx][j], self.keys[idx * 2 + j], op);
        }
    }
}
#[derive(Default)]
pub(super) struct WheelTravel {
    scaled: Sources,
    native: Sources,
    lines: [Sum; 2],
    pixels: [Sum; 2],
    distance: f64,
}
pub(super) fn checked(delta: [f64; 2]) -> Result<(), Refusal> {
    ffi::gs_travel_valid(delta[0], delta[1])
        .unwrap()
        .then_some(())
        .ok_or_else(invalid_travel)
}
impl WheelTravel {
    pub(super) fn add(
        &mut self,
        delta: [f64; 2],
        distance: f64,
        axis: bool,
    ) -> Result<(), Refusal> {
        let p = ffi::gs_wheel_add(delta[0], delta[1], distance, self.distance).unwrap();
        if p.tag == 0 {
            return Err(invalid_travel());
        }
        if axis {
            self.native.add([p.unit; 2], [p.x, p.y]);
        }
        if p.tag == 3 {
            for (line, pixels) in self.lines.iter_mut().zip(&mut self.pixels) {
                line.merge(pixels, self.distance, 3);
                pixels.clear();
            }
        }
        let dst = match p.tag {
            1 => &mut self.lines,
            2 | 3 => {
                self.distance = p.unit;
                &mut self.pixels
            }
            _ => unreachable!(),
        };
        for (part, value) in dst.iter_mut().zip([p.x, p.y]) {
            part.add(value);
        }
        Ok(())
    }
    fn run(&mut self, read: bool) -> ([f32; 2], [i32; 2]) {
        let mut flow = ffi::gs_wheel_flow(
            self.distance,
            self.scaled.rows.len().try_into().unwrap(),
            self.native.rows.len().try_into().unwrap(),
            read,
        )
        .unwrap();
        let mut total = Default::default();
        let steps = loop {
            match flow.effect {
                1 => self.scaled.borrow(
                    flow.at,
                    if flow.read == 1 {
                        &mut total
                    } else {
                        &mut self.lines
                    },
                    1,
                ),
                2 => self.native.borrow(flow.at, &mut total, 2),
                3 => {
                    return (
                        total.map(|sum| f32::from_bits(ffi::gs_wheel_axis(sum.values()).unwrap())),
                        [0; 2],
                    )
                }
                4 => break self.lines.each_mut().map(|part| part.step(1.)),
                5 => {
                    break std::array::from_fn(|i| {
                        self.pixels[i].merge(&self.lines[i], flow.distance, 1);
                        self.lines[i].clear();
                        self.pixels[i].step(flow.distance)
                    })
                }
                _ => unreachable!(),
            }
            ffi::gs_wheel_next(&mut flow).unwrap();
        };
        self.native.rows.clear();
        self.scaled.rows.clear();
        ([0.; 2], steps)
    }
}
impl Devices {
    fn reset_travel(&mut self, at: Option<Tick>) {
        let plan = ffi::gs_reset_travel(at.is_some(), self.due).unwrap();
        if plan & 1 != 0 {
            self.locked = false;
        }
        if plan & 2 != 0 {
            self.pending = false;
            self.motion.iter_mut().for_each(Sum::clear);
            self.scroll = None;
        }
        if plan & 4 != 0 {
            self.epoch = ffi::gs_device_epoch(true, true, self.epoch).unwrap();
            self.restart(at.unwrap());
        }
        self.due = plan & 8 != 0;
    }
    pub(super) fn replace(&mut self, at: Tick) {
        self.reset_travel(Some(at));
    }
    pub(super) fn withdraw(&mut self) {
        self.reset_travel(None);
    }
    pub(super) fn flush_travel<const WHEEL: bool>(&mut self, at: Tick) {
        self.pending = false;
        let motion = self.motion.each_mut().map(|p| {
            let v = p.grid();
            p.clear();
            v
        });
        let events = ffi::gs_travel_events(
            motion[0],
            motion[1],
            WHEEL,
            self.scroll.is_some(),
            self.wants_wheel_travel,
        )
        .unwrap();
        if events & 1 != 0 {
            self.raw(MOUSE, RawEvent::Motion(motion), at);
        }
        if events & 2 != 0 {
            let scroll = self.scroll.as_mut().unwrap();
            let [x, y] = if events & 4 != 0 {
                scroll.run(true).0
            } else {
                [0.; 2]
            };
            let [sx, sy] = scroll.run(false).1;
            let next = ffi::gs_wheel_events(x.to_bits(), y.to_bits(), sx, sy).unwrap();
            if next & 1 != 0 {
                self.raw(MOUSE, RawEvent::WheelTravel([x, y]), at);
            }
            if next & 2 != 0 {
                self.raw(MOUSE, RawEvent::Wheel([sx, sy]), at);
            }
        }
    }
}
impl<V: crate::ViewStorage> Session<V> {
    pub fn wheel_scaled(&mut self, delta: [f64; 2], factors: [f64; 2]) -> Result<(), Refusal> {
        self.admit_scaled_wheel(delta, factors, false)
    }
    pub fn canvas_wheel(&mut self, delta: [f64; 2], factors: [f64; 2]) -> Result<(), Refusal> {
        self.admit_scaled_wheel(delta, factors, true)
    }
    fn admit_scaled_wheel(
        &mut self,
        d: [f64; 2],
        f: [f64; 2],
        canvas: bool,
    ) -> Result<(), Refusal> {
        call!(self, |s| {
            s.ready()?;
            s.run_resume_before_input()?;
            if ffi::gs_device_playing(s.supplied, !s.sim_mut().is_paused()).unwrap() {
                let r = s.rules()?;
                let code = ffi::gs_admit_wheel(
                    canvas,
                    r.locked,
                    r.wants_wheel,
                    r.wheel,
                    r.pending,
                    d[0],
                    d[1],
                    f[0],
                    f[1],
                )
                .unwrap();
                match code {
                    194 => return Err(invalid_travel()),
                    195 => return Err(wheel_unavailable()),
                    0 => (),
                    1 | 2 => {
                        r.scroll.get_or_insert_default().scaled.add(f, d);
                        r.pending = code == 2;
                        if code == 2 {
                            s.nudged = true;
                        }
                    }
                    _ => unreachable!(),
                }
            }
            Ok(())
        })
    }
    pub fn device_epoch(&self) -> u32 {
        let rules = self
            .devices
            .as_ref()
            .and_then(|d| d.downcast_ref::<Devices>());
        ffi::gs_device_epoch(
            rules.is_some(),
            false,
            rules.map(|d| d.epoch).unwrap_or_default(),
        )
        .unwrap()
    }
    pub(crate) fn withdraw_if_paused(&mut self) -> Result<(), Refusal> {
        let paused = self.restored.is_some() && self.sim_mut().is_paused();
        if ffi::gs_paused_withdraw(self.restored.is_some(), paused).unwrap() {
            self.restored.unwrap()(self, DeviceTurn::Withdraw)?;
        }
        Ok(())
    }
    pub fn wants_pointer(&self) -> bool {
        self.wants_device(true)
    }
    pub fn wants_canvas_wheel(&self) -> bool {
        self.wants_device(false)
    }
    fn wants_device(&self, pointer: bool) -> bool {
        let active =
            ffi::gs_device_playing(self.supplied, self.sim().is_some_and(|s| !s.is_paused()))
                .unwrap();
        let d = self
            .devices
            .as_ref()
            .and_then(|d| d.downcast_ref::<Devices>());
        ffi::gs_wants_device(
            active,
            pointer,
            d.is_some_and(|r| r.wants_pointer),
            d.is_some_and(|r| r.wants_wheel),
        )
        .unwrap()
    }
}
