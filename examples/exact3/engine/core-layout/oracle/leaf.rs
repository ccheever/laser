pub fn leaf_policy(kind: LayoutKind) -> [u32; 2] {
    let source = Rc::new(RefCell::new(TextSource::default()));
    let leaf = CoreLeaf::with_natural(
        kind,
        DriverText::default(),
        None,
        font_size(kind, &ComputedStyle::default()),
        None,
        None,
        source,
        Rc::default(),
    );
    [
        crate::CoreLayoutDriver::is_measured_leaf(kind) as u32,
        leaf.natural_block_is_final() as u32,
    ]
}

// Exercise the actual mutation and transaction methods in both builds.
// Slot 0 is absent. The other slots have solver keys and independent generations.
pub fn size_driver() -> impl FnMut(u32, u32, u32, u32, bool, u32, u32) -> (u64, u64, u64) {
    let mut d = crate::inspectable_driver();
    d.begin();
    for slot in 1..=32 {
        let id = SlotId {slot, generation: 9};
        assert!(d.mount(id, None, LayoutKind::Image, &ComputedStyle::default(), "", None).unwrap());
    }
    while !d.commit() {}
    d.begin();
    move |op, slot, node, kind, present, w, h| {
        let id = SlotId {slot, generation:9};
        let mut code = 0;
        let old = d.intrinsic.get(&id).copied();
        match op {
            0 => (),
            1 => {
                let backup = d.nodes.find_mut(&crate::slot_key(id)).map(|m| {
                    let backup=(m.key,m.kind,m.is_caption);
                    m.kind=LayoutKind::ALL[kind as usize];
                    m.is_caption=node==2;
                    if node==3 {m.key=None;}
                    backup
                });
                let before=d.releafed.len();
                let size=present.then(||(f32::from_bits(w),f32::from_bits(h)));
                code=match d.set_image_intrinsic(id,size) {
                    Err(CoreFault::TypeMismatch)=>1,
                    Err(CoreFault::MalformedStyle)=>2,
                    Err(CoreFault::StaleSlot)=>3,
                    Err(e)=>panic!("{e:?}"),
                    Ok(()) if d.releafed.len()!=before=>4,
                    Ok(()) if old==d.intrinsic.get(&id).copied()=>0,
                    Ok(()) if kind==LayoutKind::Image as u32=>5,
                    Ok(())=>6,
                };
                if let Some(backup)=backup {
                    let m=d.nodes.find_mut(&crate::slot_key(id)).unwrap();
                    (m.key,m.kind,m.is_caption)=backup;
                }
            }
            2 => {d.clear_intrinsic(id);if old.is_some(){code=6;}}
            3 => {while !d.commit() {} d.begin();}
            4 => {while d.rollback().is_none() {} d.begin();}
            _ => unreachable!()
        }
        let value=d.intrinsic.get(&id).copied().map_or(0,|(w,h)| ((w.to_bits() as u64)<<32)|h.to_bits() as u64);
        let state=d.intrinsic.len() as u64 | ((d.intrinsic_before.is_some() as u64)<<32);
        (code,value,state)
    }
}
