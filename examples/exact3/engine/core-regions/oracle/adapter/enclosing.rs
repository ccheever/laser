        let calls: Vec<_> = core::iter::successors(self.call, |link| link.caller.call).collect();
        let rows: Vec<_> = calls.iter().flat_map(|link| [link.def, link.slot_arm.unwrap_or(u32::MAX)]).collect();
        let index = regions_k::ffi::cr_fill(&rows, def).unwrap();
        let link = calls.get(index as usize)?;
        let arm = rows[index as usize * 2 + 1];
        if let Some(hook) = hook {
            hook.entered_fill();
        }
        Some((link.context, arm, link.caller))
    }

    fn site(self, region: u32, node: String, context: &Context<Value>) -> SoleSite {
        let chain: Vec<_> = core::iter::successors(self.chain, |link| link.up).collect();
        let kinds: Vec<_> = chain.iter().map(|link| u8::from(link.frame.lazy.is_some())).collect();
        let mut order = vec![0; kinds.len()*2];
        assert!(regions_k::ffi::cr_enclosing(&kinds, &mut order).unwrap());
        let frames = order.chunks_exact(2).map(|entry| {
            let source = &chain[entry[0] as usize].frame;
            Enclosing {
                context: source.context.clone(),
                region: source.region,
                value: source.value.clone(),
                index: source.index,
                lazy: match entry[1] {
                    1 => None,
                    2 => source.lazy.clone(),
                    _ => unreachable!(),
                },
            }
        }).collect();
        SoleSite {
            region,
            path: child_path(&node, 0),
            node,
            frames,
            context: context.clone(),
            call: self.call.map(|link| link.use_id),
        }
    }
}
