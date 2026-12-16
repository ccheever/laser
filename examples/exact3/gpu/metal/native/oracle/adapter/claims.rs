        // The association is the live cross-device value. A cloned Layer's
        // private record cannot stand in for a read under this monitor.
        let mut row = gm_owners::GmLayer {
            layer: object.addr() as u64,
            claim: objc2::ffi::objc_getAssociatedObject(object, key).addr() as u64,
            ..Default::default()
        };
        let old = pointer(expected);
        let next = pointer(replacement);
        if expected.is_some() && !gm_owners::gm_layer_claim(&mut row, old as usize as u64, true).unwrap() {
            return false;
        }
        if replacement.is_some() && !gm_owners::gm_layer_claim(&mut row, next as usize as u64, false).unwrap() {
            return false;
        }
        if expected.is_none() && replacement.is_none() && !gm_host::gm_native_claim(row.claim, 0).unwrap() {
            return false;
        }
        // Publish only a token still held by the caller. Keep the original
        // pointer provenance and make one SDK write, even for replacement.
        let value = if row.claim == 0 {
            std::ptr::null_mut()
        } else {
            assert_eq!(row.claim, next as usize as u64);
            next
        };
        objc2::ffi::objc_setAssociatedObject(
            object,
            key,
            value,
            objc2::ffi::OBJC_ASSOCIATION_RETAIN_NONATOMIC,
        );
    }
    true
}
