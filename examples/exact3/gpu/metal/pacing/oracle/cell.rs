fn cell_paths() {
    for mask in 0..8 {
        let held = mask & 1 != 0;
        let owned = mask & 2 != 0;
        let incoming = mask & 4 != 0;
        for op in 0..3 {
            let shared=Shared::default();
            let mut old=loan(3);
            if owned { old.drawable=Some(ffi::SendDrawable(None)); }
            let initial=held.then_some(old);
            let release=initial.as_ref().map_or(0,|p| if p.drawable.is_some() {2} else {1});
            let serial=if incoming {u64::MAX} else {9};
            let bits=if owned {0x7ff8000000004501u64} else {1<<63};
            {
                let mut slot=shared.slot();
                slot.pending=initial.into();
                slot.delivered=if op==1 {8} else {serial-1};
            }
            let mut p=loan(8);
            if incoming { p.drawable=Some(ffi::SendDrawable(None)); }
            p.update.arrived=f64::from_bits(bits);
            match op {
                0 => { shared.slot().pending.take(); }
                1 => shared.put_back(p,false),
                _ => assert!(!shared.deliver(p.drawable,p.update,0)),
            }
            let result=shared.slot().pending.take();
            let stored=result.is_some();
            let next=result.map_or(0,|p| {
                assert_eq!(p.update.arrived.to_bits(),bits);
                assert_eq!(p.drawable.is_some(),incoming);
                p.update.serial
            });
            println!("gm_test_cell(held: {held},owned: {owned},incoming: {incoming},op: {op},serial: {serial},bits: {bits},release: {release},stored: {stored},next: {next})");
        }
    }
}
