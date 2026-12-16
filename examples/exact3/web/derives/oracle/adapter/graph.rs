impl Graph {
    fn close(&self, seeds: &[usize]) -> Result<Vec<bool>, String> {
        let mut ops = self.program.clone();
        for (src, row) in self.edges.iter().enumerate() {
            for &dst in row {
                ops.extend([63, 0, src as u32, dst as u32, 0]);
            }
        }
        let mut flags = vec![0; self.edges.len()];
        let roots = seeds.iter().map(|&v| v as u32).collect::<Vec<_>>();
        let count = crate::derives_k::web_visit_writes(
            self.carried as u8,
            flags.len() as u32,
            &ops,
            &self.urls,
            &roots,
            &mut flags,
        )
        .unwrap();
        if count == -4 {
            return Err("visit writes need a structured expression stack".into());
        }
        if count < 0 {
            return Err(format!("visit graph refused ({count})"));
        }
        Ok(flags.into_iter().map(|v| v != 0).collect())
    }

    fn code(
        &mut self,
        plan: &Plan,
        code: Code,
        params: usize,
        frame: usize,
        action: Option<usize>,
    ) -> Result<usize, String> {
        self.program.extend([61, 0, params as u32, frame as u32, 0]);
        for instruction in instructions(plan.code(code)) {
            let op = instruction
                .map_err(|error| format!("visit writes need valid plan code: {error:?}"))?;
            let mut id = op.args[0] as u32;
            let mut aux = 0;
            let mut extra = 0;
            match op.op {
                Opcode::LoadItem | Opcode::LoadBound if self.carried => {
                    aux = if let Some(a) = action {
                        self.capture(a, id as usize)
                    } else {
                        self.frame_at(frame, id as usize)
                    } as u32;
                }
                Opcode::PendingMutation | Opcode::FailedMutation | Opcode::FailureMutation
                    if !self.carried =>
                {
                    aux = plan.mutations[id as usize].slot.0;
                }
                Opcode::Record => aux = plan.types[id as usize].fields.len,
                Opcode::Command => aux = op.args[1] as u32,
                Opcode::StoreSlot
                    if self.carried && plan.router == Some(exact_plan::SlotsId(id)) =>
                {
                    if let Some(action) = action {
                        aux = self.value([]) as u32 + 1;
                        self.sinks
                            .push((Sink::Route { action, pc: op.pc }, aux as usize - 1));
                    }
                }
                Opcode::Send => {
                    aux = op.args[2] as u32;
                    if self.carried {
                        extra = self.urls.len() as u32;
                        self.urls.resize(self.urls.len() + aux as usize, 0);
                        let source = StrId(op.args[1] as u32);
                        if let (Some(action), Some(args)) =
                            (action, self.url_args.get(&source).cloned())
                        {
                            let target = self.value([]);
                            self.sinks.push((
                                Sink::Mutation {
                                    action,
                                    mutation: id as usize,
                                    source,
                                },
                                target,
                            ));
                            for i in args {
                                if i >= aux as usize {
                                    return Err(
                                        "visit writes need a structured expression stack".into()
                                    );
                                }
                                self.urls[extra as usize + i] = target as u32 + 1;
                            }
                        }
                    } else {
                        id = plan.mutations[id as usize].slot.0;
                    }
                }
                _ => {}
            }
            self.program
                .extend([op.op as u32, op.pc as u32, id, aux, extra]);
        }
        let dest = self.value([]);
        self.program.extend([62, 0, dest as u32, 0, 0]);
        Ok(dest)
    }
}
