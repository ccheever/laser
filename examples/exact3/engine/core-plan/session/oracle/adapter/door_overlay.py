"""Lend the mounted data book and the typed answer for K's preflight."""


def install_door(path, replace):
    replace(path, "        if SELECT & crate::STATEFUL == 0 {", "        let checker =", """
        let offer = match &reply { None => 0, Some((_, Ok(_))) => 1, Some((_, Err(_))) => 2 };
        let mut door = port::ReplyDoor::new(SELECT, DATA, offer)?;
        let mounted = self.state.parts_mut();
        door.answer(u32::from(mounted.is_some()), b"")?;
        let (state, font) = mounted.unwrap();
""")
    replace(path, "        let (cap, reply) = if DATA {", "        let failure = reply.as_ref()", """
        let mut target = None;
        let mut ty = None;
        while door.step() < 14 {
            match door.step() {
                2 => {
                    let response = match state.data.as_mut() {
                        None => 0,
                        Some(data) => {
                            target = data.target(reply.as_ref().unwrap().0);
                            match target {
                                None => 1,
                                Some(crate::WorkTarget::Mutation { .. }) => 2,
                                Some(crate::WorkTarget::Resource(_)) => 3,
                                Some(crate::WorkTarget::Member { .. }) => 4,
                            }
                        }
                    };
                    door.answer(response, b"")?;
                }
                3 => {
                    ty = Some(state.data.as_mut().unwrap().reply_type(&self.plan, target.unwrap()));
                    door.answer(0, b"")?;
                }
                4 => {
                    let value = reply.as_ref().unwrap().1.as_ref().unwrap();
                    let code = checker.check(&self.plan, 3, ty.unwrap(), value);
                    #[cfg(debug_assertions)]
                    self.core.table_work().count(|c| c.rows_visited += u64::from(checker.1.get()));
                    door.answer(code, b"")?;
                }
                5 => {
                    let failed = state.data.as_mut().unwrap().reserve_failure().is_err();
                    door.answer(u32::from(failed), b"")?;
                }
                6 => {
                    let Some(crate::WorkTarget::Resource(r)) = target else { unreachable!() };
                    door.answer(0, self.plan.str(self.plan.resources[r].source).as_bytes())?;
                }
                op => panic!("reply preflight request {op}"),
            }
        }
        let reply = match door.step() { 14 => None, _ => reply };
        let cap = reply.as_ref().map(|(cap, _)| *cap);
""")
    replace(path, "        let account_landed = match (target, &reply)", "        let operation = ", """
        let account_landed = match door.account() {
            false => None,
            true => {
                let Some(crate::WorkTarget::Resource(r)) = target else { unreachable!() };
                Some((r, reply.as_ref().unwrap().1.as_ref().unwrap().clone()))
            }
        };
""")
    replace(path, "            let (reply, mutation_reply, member_reply) = match", "            let mutation_changes =", """
            let (reply, mutation_reply, member_reply) = match door.step() {
                14 => (None, None, None),
                15 => (None, reply, None),
                16 => {
                    let Some(crate::WorkTarget::Resource(r)) = target else { unreachable!() };
                    (Some((r, reply.unwrap().1)), None, None)
                }
                17 => {
                    let Some(crate::WorkTarget::Member { family, id }) = target else { unreachable!() };
                    (None, None, Some((family, id, reply.unwrap().1)))
                }
                op => panic!("unresolved reply {op}"),
            };
""")
