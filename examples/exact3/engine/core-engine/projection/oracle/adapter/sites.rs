        let mut needs=[0u8;17];
        needs[0]=exact_core_plan::needs_paint_order(_uses) as u8;
        needs[1]=exact_core_plan::visibility::selected(_uses) as u8;
        needs[2]=exact_core_plan::sets_root_font(_uses) as u8;
        #[cfg(exact_native)]
        {
            for (i,name) in ["prop.navigationKey","prop.navigationBar","prop.navigationScroll",
                "","node.NativeView","handlers.event.submit","handlers.event.focus",
                "handlers.event.blur","","style.scroll_snap_type","style.scroll_snap_align",
                "","handlers.event.refresh","prop.refreshing"].iter().enumerate() {
                needs[i+3]=_uses.contains_key(*name) as u8;
            }
            needs[6]=crate::native::needs_dialogs(plan) as u8;
            needs[11]=links.native.is_some_and(|n|n.snap.is_some()) as u8;
            needs[14]=crate::carried::uses_reorder(_uses) as u8;
        }
        let sites=exact_core_plan::mount_order(plan,links.regions).into_iter()
            .map(|id|Site::with_styles(plan,id,None,links.clips)).collect::<Vec<_>>();
        let marked=sites.iter().map(|s|s.root as u8).collect::<Vec<_>>();
        let mut offsets=vec![0;sites.len()];
        let grant=ce_bindings::ce_sites_new(SELECT,links.property_mask,&needs,&marked,&mut offsets).unwrap();
        assert_ne!(grant,u64::MAX);
        let flags=(grant>>32) as u32;
        let roots=offsets[..grant as u32 as usize].iter().copied().map(SlotId::initial).collect();
        let stacking=flags&1!=0;
        let hidden_text=flags&2!=0;
        #[cfg(exact_core_no_std)]
        if stacking {
            return Err("paint order needs the kernel's stacking rules, which a product built without the standard library does not link; build the product with the standard library".into());
        }
        let mut authored=Vec::new();
        for site in sites {
            authored.push(Self::kind(plan,site,None,hidden_text).map_err(fault)?);
        }
        #[cfg(exact_native)]
        debug_assert!(SELECT & exact_core_plan::NATIVE_BAR !=0 || flags&8==0,
                      "prop.navigationKey: regenerate the product links with its bar");
