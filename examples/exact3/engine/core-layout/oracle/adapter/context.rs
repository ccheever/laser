    fn table_context(&self, slot: SlotId) -> Option<Context> {
        let meta = self.nodes.find(&slot_key(slot))?;
        let next = |parent| {
            cl_abi::cl_table_context(
                meta.kind as u32,
                meta.style.written(StylePropId::DISPLAY),
                meta.style.display == CoreDisplay::None,
                matches!(meta.style.display, CoreDisplay::Flex | CoreDisplay::Grid),
                parent,
            ).unwrap()
        };
        let mut context = next(4);
        if context == 4 {
            let parent = match meta.parent.and_then(|id| self.table_context(id)) {
                None => 0,
                Some(Context::Table) => 1,
                Some(Context::Block) => 2,
                Some(Context::Items) => 3,
            };
            context = next(parent);
        }
        match context {
            0 => None,
            1 => Some(Context::Table),
            2 => Some(Context::Block),
            3 => Some(Context::Items),
            _ => unreachable!(),
        }
    }
