    pub fn register_dsl(&mut self, node: u64, dsl: &str) -> u32 {
        self.bind_gesture(node, Some(dsl))
    }
    pub fn register_height_handle(&mut self, node: u64) -> u32 {
        self.bind_gesture(node, None)
    }
    fn bind_gesture(&mut self, node: u64, dsl: Option<&str>) -> u32 {
        use exact_motion::gesture::{GestureProgram, ReleaseRule, ScrollPolicy, TransferBounds};
        let now = self.engine.now();
        let mut st = [0; 4];
        let mut program = None;
        let mut pending = None;
        let mut op = k::ah_registration_start(&mut st, dsl.is_none()).unwrap();
        loop {
            let prop = || match st[1] {
                0 => Property::Translate,
                1 => Property::Scale,
                2 => Property::Rotate,
                3 => Property::Opacity,
                _ => unreachable!(),
            };
            let reply = match op {
                0 => return 0,
                1 => {
                    if let GestureProgram::Single(mut p) =
                        GestureProgram::height_drag(node, 0.0, f32::MAX.into(), Vec::new())
                    {
                        p.release = ReleaseRule::ReturnToRest;
                        p.bounds = TransferBounds::Clamp {
                            min: 0.0,
                            max: f32::MAX.into(),
                        };
                        p.scroll = ScrollPolicy::BlockScroll;
                        program = Some(GestureProgram::Single(p));
                    }
                    u32::from(program.is_some())
                }
                2 => u32::from(self.engine.value(node, prop()).is_some()),
                3 => {
                    let value =
                        Value::new(f64::from(k::ah_registration_value(st[1]).unwrap()), 0.0);
                    self.drive_frame(
                        1,
                        now,
                        node,
                        None,
                        Some(Change {
                            node,
                            property: prop(),
                            value,
                            velocity: None,
                        }),
                    );
                    0
                }
                4 => {
                    let spring = Transition::new(
                        TransitionProperty::All,
                        0.0,
                        TimingFunction::Spring(PlatformFeel::android().spring),
                    );
                    let _ = self.engine.set_transitions(node, Transitions(vec![spring]));
                    0
                }
                5 => {
                    pending = self.runtime.register(program.take().unwrap()).ok();
                    u32::from(pending.is_some())
                }
                6 => {
                    pending = self
                        .runtime
                        .register_dsl(node, dsl.unwrap())
                        .ok()
                        .and_then(|v| v.first().copied());
                    u32::from(pending.is_some())
                }
                7 => self
                    .runtime
                    .primary_gesture_id(pending.take().unwrap())
                    .map_or(0, |id| id.0),
                8 => {
                    self.queue(1, node, 0, &mut []);
                    0
                }
                9 => return st[3],
                _ => unreachable!(),
            };
            op = k::ah_registration_reply(&mut st, reply).unwrap();
        }
    }
