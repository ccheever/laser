thread_local! {
    static READS: Cell<u32> = const { Cell::new(0) };
    static WRITES: Cell<u32> = const { Cell::new(0) };
}

fn begin(value: *mut c_void) {
    assert!(!LOCKED.get());
    VALUE.set(value);
    READS.set(0);
    WRITES.set(0);
}

fn end() -> (*mut c_void, u32) {
    assert!(!LOCKED.get());
    assert_eq!(READS.get(), 1);
    let writes = WRITES.get();
    assert!(writes <= 1);
    (VALUE.get(), writes)
}

fn address(token: &Claim) -> *mut c_void {
    NonNull::from(&*token.0).cast().as_ptr()
}

fn all_swaps() {
    let tokens = [None, Some(Claim(Box::new(1))), Some(Claim(Box::new(2)))];
    let ptr = |i: usize| tokens[i].as_ref().map_or(std::ptr::null_mut(), address);
    for current in 0..3 {
        for expected in &tokens {
            for replacement in &tokens {
                begin(ptr(current));
                let ok = reference::swap(&CAMetalLayer, expected.as_ref(), replacement.as_ref());
                let result = end();
                assert_eq!(result.1, u32::from(ok));
                begin(ptr(current));
                let actual = adapter::swap(&CAMetalLayer, expected.as_ref(), replacement.as_ref());
                assert_eq!((actual, end()), (ok, result));
            }
        }
    }
}

fn swap_claim(swap: fn(&CAMetalLayer, Option<&Claim>, Option<&Claim>) -> bool) -> bool {
    let old = Claim(Box::new(1));
    let next = Claim(Box::new(2));
    begin(address(&old));
    let changed = swap(&CAMetalLayer, Some(&old), Some(&next));
    let result = end();
    assert_eq!(result, if changed { (address(&next), 1) } else { (address(&old), 0) });
    changed
}

fn claim_layer(claim: fn(&CAMetalLayer) -> Result<Claim, String>) -> bool {
    begin(std::ptr::null_mut());
    match claim(&CAMetalLayer) {
        Ok(token) => {
            assert_eq!(end(), (address(&token), 1));
            true
        }
        Err(message) => {
            assert!(message.contains("Metal layer already attached"));
            assert_eq!(end(), (std::ptr::null_mut(), 0));
            false
        }
    }
}

fn release_layer(release: fn(&CAMetalLayer, &Claim)) -> bool {
    let old = Claim(Box::new(1));
    begin(address(&old));
    release(&CAMetalLayer, &old);
    let result = end();
    assert!(result == (address(&old), 0) || result == (std::ptr::null_mut(), 1));
    result.0.is_null()
}
