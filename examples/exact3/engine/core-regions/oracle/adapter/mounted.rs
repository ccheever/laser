    pub fn new(p: &Plan, lower: fn(&[u8]) -> Result<Vec<Step>, String>) -> Result<Self, String> {
        let arguments = crate::template::programs(p, lower, 0, p.args.len() as u32)?;
        Ok(Self {
            arguments,
            ..Self::default()
        })
    }
    pub fn mount(
        &mut self,
        plan: &Plan,
        id: SlotId,
        row: NodesId,
        control: Option<StrId>,
    ) -> Result<(), exact_core::CoreFault> {
        self.names.show(id, false)?;
        let n = u32::try_from(self.nodes.len()).unwrap();
        self.nodes.resize(self.nodes.len() + 2, 0);
        let len = regions_k::ffi::cr_sites_mount(
            &mut self.nodes,
            n,
            id.slot,
            id.generation,
            row.0,
            control.map_or(u32::MAX, |c| c.0),
            control.map_or("", |c| plan.str(c)).as_bytes(),
        )
        .unwrap();
        assert_ne!(len, u32::MAX);
        self.nodes.truncate(len as usize);
        Ok(())
    }

    fn site(&self, id: SlotId) -> u64 {
        regions_k::ffi::cr_node(&self.nodes, id.slot, id.generation).unwrap()
    }

    pub fn node(&self, id: SlotId) -> Option<NodesId> {
        let site = self.site(id);
        (site != u64::MAX).then_some(NodesId(site as u32))
    }

    pub fn handler(
        &self,
        p: &Plan,
        target: SlotId,
        occurrence: Option<NodesId>,
        kind: EventKind,
    ) -> Result<exact_plan::HandlersRow, EventError> {
        let row = occurrence.map_or_else(|| self.site(target) as u32, |r| r.0);
        let range = p
            .nodes
            .get(row as usize)
            .map(|r| r.handlers)
            .unwrap_or_default();
        let events: Vec<_> = range.iter().map(|i| p.handler(i).event as u8).collect();
        match regions_k::ffi::cr_handler(
            row,
            p.nodes.len() as u32,
            range.start,
            kind as u32,
            &events,
        )
        .unwrap()
        {
            0 => Err(EventError::UnknownTarget(target)),
            1 => Err(EventError::MissingHandler(kind)),
            i => Ok(p.handler(exact_plan::HandlersId((i - 2) as u32)).clone()),
        }
    }

    pub fn invocation(
        &self,
        p: &Plan,
        target: SlotId,
        occurrence: Option<NodesId>,
        kind: EventKind,
        payload: Option<Value>,
        scope: &mut dyn Scope,
        run: Option<fn(&[Step], &Plan, &mut dyn Scope) -> Result<Value, Trap>>,
    ) -> Result<(ActionsId, Vec<Value>), EventError> {
        let h = self.handler(p, target, occurrence, kind)?;
        let control = (self.site(target) >> 32) as u32;
        let takes = p
            .actions
            .get(h.action.0 as usize)
            .map_or(0, |a| a.params.len);
        #[cfg(all(feature = "app-modules", not(exact_core_no_std)))]
        let named = p.view_event_name(&h).is_some();
        #[cfg(not(all(feature = "app-modules", not(exact_core_no_std))))]
        let named = false;
        let mut params = Vec::new();
        loop {
            let i = params.len() as u32;
            match regions_k::ffi::cr_invocation(
                kind as u32,
                i,
                h.args.len,
                takes,
                payload.is_some(),
                control != u32::MAX,
                named,
                run.is_some(),
            )
            .unwrap()
            {
                0 => break,
                1 => {
                    params.extend(payload);
                    break;
                }
                2 => return Err(EventError::ControlPayload(p.str(StrId(control)).into())),
                #[cfg(all(feature = "app-modules", not(exact_core_no_std)))]
                3 => {
                    let row = occurrence
                        .or_else(|| self.node(target))
                        .ok_or(EventError::UnknownTarget(target))?;
                    let text = payload
                        .as_ref()
                        .and_then(Value::as_str)
                        .ok_or(EventError::MissingHandler(kind))?;
                    return named_event(p, row, text);
                }
                4 => return Err(EventError::Argument(Trap::Malformed { pc: 0 })),
                5 => params.push(
                    run.unwrap()(&self.arguments[(h.args.start + i) as usize], p, scope)
                        .map_err(EventError::Argument)?,
                ),
                _ => unreachable!(),
            }
        }
        Ok((h.action, params))
    }
}
