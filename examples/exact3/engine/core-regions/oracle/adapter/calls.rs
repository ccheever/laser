use regions_k::ffi;
pub struct Call {
    row: [u32; 5],
    args: Vec<Body>,
}

pub(crate) fn programs(p: &Plan, lower: Lower, start: u32, len: u32) -> Result<Vec<Body>, String> {
    let mut args = Vec::with_capacity(len as usize);
    let mut error = None;
    loop {
        let next = ffi::cr_program(start, len, u32::try_from(args.len()).map_err(|_| "components.unlinked")?, error.is_none()).unwrap();
        match next {
            0 => return Ok(args),
            u64::MAX => return Err(error.unwrap_or_else(|| "components.unlinked".into())),
            _ => match lower(p.code(p.args[(next - 1) as usize].expr)) {
                Ok(b) => args.push(b),
                Err(e) => error = Some(e),
            },
        }
    }
}

pub(super) fn lower_calls(
    p: &Plan,
    lower: Lower,
    scopes: &[ComponentScope],
) -> Result<Vec<Rc<Call>>, String> {
    let mut calls = Vec::new();
    for (u, s) in p.component_uses.iter().zip(scopes) {
        let mut row = [0; 5];
        if !ffi::cr_call(
            p.component_def(u.def).props.start,
            u.args.start,
            u.args.len,
            s.captured,
            s.slot_arm.map_or(u32::MAX, |a| a.0),
            &mut row,
        )
        .unwrap()
        {
            return Err("components.unlinked".into());
        }
        let args = programs(p, lower, row[1], row[2])?;
        calls.push(Rc::new(Call { row, args }));
    }
    Ok(calls)
}

pub(super) fn link_path(path: &str, kind: u8, id: u32) -> String {
    let mut out = vec![0; crate::extent(path.len(),1,15).expect("component path exceeds K capacity") as usize];
    let len = ffi::cr_link_path(path.as_bytes(), kind, id, &mut out).unwrap() as usize;
    assert!(len <= out.len());
    out.truncate(len);
    String::from_utf8(out).unwrap()
}

impl Call {
    pub(super) fn frame<'a>(
        &'a self,
        region: u32,
        context: &Context<Value>,
        outer: &'a mut dyn Scope,
        track_owned: bool,
        captured: Option<Rc<[Value]>>,
    ) -> crate::ComponentFrame<'a> {
        let flags = ffi::cr_frame(&self.row, captured.is_some()).unwrap();
        let props = if flags & 1 != 0 {
            crate::Props::Captured(captured.unwrap())
        } else {
            crate::Props::Lazy {
                args: &self.args,
                cache: vec![None; self.row[2] as usize],
            }
        };
        crate::ComponentFrame {
            carrier_region: region,
            props_start: self.row[0],
            props,
            context: context.clone(),
            initializing: Default::default(),
            outer,
            track_owned,
        }
    }
}
impl Forest {
    pub(super) fn enter_component<'a>(
        &'a self,
        p: &Plan,
        (id, path, slots): (u32, &str, ScopePath<'a>),
        caller: CallerScope<'a>,
        previous: &Instances<Value>,
        writes: &LocalWrites<Value>,
        live: &mut Instances<Value>,
    ) -> Result<ComponentCall<'a>, Trap> {
        let use_id = exact_plan::ComponentUsesId(id);
        let u = p.component_use(use_id);
        let def = p.component_def(u.def);
        let path = link_path(path, b'u', id);
        let call = &self.calls[id as usize];
        let mut values = Vec::new();
        let mut phase = 0;
        let mut error = None;
        let captured = loop {
            phase = ffi::cr_enter(&call.row, crate::count32(values.len())?, phase, error.is_none()).unwrap();
            match phase {
                0 => return Err(error.unwrap()),
                1 => match run(&call.args[values.len()], p, caller.base) {
                    Ok(v) => values.push(v),
                    Err(e) => error = Some(e),
                },
                2 => break Some(Rc::<[Value]>::from(values)),
                3 => break None,
                _ => unreachable!(),
            }
        };
        let flags = ffi::cr_frame(&call.row, captured.is_some()).unwrap();
        let mut frame = call.frame(
            p.arm(def.arm).region.0,
            caller.context,
            caller.base,
            caller.track_owned,
            captured.clone(),
        );
        if let Some(props) = captured {
            let programs = &self.initializers;
            let bodies = programs.arm(def.arm.0 as usize);
            let result = live.enter_component(
                previous,
                writes,
                caller.context,
                path.clone(),
                frame.carrier_region,
                id,
                call.row[0],
                props,
                || {
                    let mut state = [0; 2];
                    let mut value = None;
                    let mut trap = None;
                    let mut ok = true;
                    loop {
                        let action = ffi::cr_init(&mut state, crate::count32(bodies.len())?, ok).unwrap();
                        match action {
                            0 => return Err(trap.unwrap()),
                            4 => return Ok(core::mem::take(&mut frame.initializing)),
                            _ => {}
                        }
                        let (slot, body) = &programs.bodies[bodies[state[0] as usize] as usize];
                        match action {
                            1 => match run(body, p, &mut frame) {
                                Ok(v) => value = Some(v),
                                Err(e) => {
                                    trap = Some(e);
                                    ok = false;
                                }
                            },
                            2 => ok = value.as_ref().unwrap().conforms(p, p.slot(*slot).ty),
                            3 => {
                                frame.initializing.insert(slot.0, value.take().unwrap());
                            }
                            5 => {
                                return Err(Trap::SlotValue {
                                    slot: slot.0 as usize,
                                    typed: value.unwrap().typed(p, p.slot(*slot).ty),
                                })
                            }
                            _ => unreachable!(),
                        }
                    }
                },
            );
            match result {
                Ok(c) => frame.context = c,
                Err(e) => error = Some(e),
            }
        }
        if ffi::cr_enter(&call.row, call.row[2], phase, error.is_none()).unwrap() != 4 {
            return Err(error.unwrap());
        }
        let link = ComponentLink {
            frame: Link {
                frame: Enclosing {
                    region: frame.carrier_region,
                    value: None,
                    index: None,
                    context: frame.context.clone(),
                    lazy: (flags & 2 != 0).then(|| call.clone()),
                },
                up: slots.chain,
            },
            call: (flags & 4 != 0).then_some(SlotLink {
                def: u.def.0,
                use_id,
                slot_arm: (call.row[4] != u32::MAX).then_some(call.row[4]),
                context: caller.context,
                caller: slots,
            }),
        };
        Ok(ComponentCall {
            body: Group::Arm(def.arm.0),
            path,
            frame,
            link,
        })
    }
}
