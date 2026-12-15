    fn projection_loan(&self, session: u64, revision: u64, generation: u32, sizes: &[ImageSize],
                       primary: bool) -> (Vec<u64>, Vec<u8>, Vec<Option<exact_core::SlotId>>) {
        let mut words = vec![self.view.scene.session(),session,revision,generation as u64,
            primary as u64,self.session.is_some() as u64,self.host.native_button_sizing as u64];
        let mut bytes = Vec::new();
        let mut slots = Vec::new();
        let text = |bytes: &mut Vec<u8>, source: &str| {
            let span = bytes.len() as u64 | ((source.len() as u64)<<32);
            bytes.extend_from_slice(source.as_bytes());
            span
        };
        let snapshot = self.view.scene.snapshot();
        #[cfg(exact_canvas_images)]
        let portable = self.view.sites.portable_symbols;
        #[cfg(not(exact_canvas_images))]
        let portable = false;
        let style = self.session.as_ref().map(|s| s.style_reader());
        for v in sizes {
            let mut w = [0u64; 16];
            w[0] = v.session;
            w[1] = v.revision;
            w[2] = v.node.into();
            w[3] = v.generation.into();
            w[4] = text(&mut bytes, &v.source);
            w[5] = v.width.to_bits().into();
            w[6] = v.height.to_bits().into();
            w[7] = snapshot.item(v.node).map_or(u64::MAX,|item| item.node.generation.into());
            let mut slot = None;
            if let Some(style) = &style {
                let reader = style.reader();
                slot = self.view.numbers.resolve(&reader, v.node);
                if let Some((id,row)) = slot.and_then(|id| reader.get(id).map(|r|(id,r))) {
                    w[8] = row.mount_generation.into();
                    w[9] = if SELECT & exact_core_plan::WINDOWS != 0 {
                        style.list_generation(id).map_or(u64::MAX, u64::from)
                    } else { u64::MAX };
                    w[10] = self.view.sites.site(style,id).is_some_and(|(_,s)| s.node_type==NodeType::Image as u8) as u64;
                    let (kind,source,_) = resolved_image_source(&row,portable).ok().flatten().unwrap_or_default();
                    w[11] = kind.into();
                    w[12] = text(&mut bytes,&source);
                    w[13] = self.view.sites.button_caption(style,&row) as u64;
                }
            }
            if let Some(&(g,(width,height))) = self.host.image_intrinsics.get(&v.node) {
                w[14] = g as u64+1;
                w[15] = width.to_bits() as u64 | ((height.to_bits() as u64)<<32);
            }
            words.extend(w);
            slots.push(slot);
        }
        (words,bytes,slots)
    }
