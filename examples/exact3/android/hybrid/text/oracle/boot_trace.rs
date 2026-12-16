// Feed the original install and boot bodies controlled host completions.
// The same substitutions exercise the adapter on a non-Android machine.
#[cfg(test)]
mod host_completions {
    use std::cell::RefCell;
    type Log = RefCell<Vec<u8>>;

    fn query_sdk_int(log: &Log) -> i32 {
        log.borrow_mut().push(1);
        31
    }
    fn read_measurer_shaper(log: &Log, present: bool) -> *mut u8 {
        log.borrow_mut().push(2);
        if present { std::ptr::dangling_mut() } else { std::ptr::null_mut() }
    }
    fn create(allow: bool, log: &Log, object: *mut u8, sdk: i32) -> Option<i32> {
        assert!(!object.is_null());
        log.borrow_mut().push(3);
        allow.then_some(sdk)
    }
    fn delete_local_ref(log: &Log, object: *mut u8) {
        assert!(!object.is_null());
        log.borrow_mut().push(4);
    }
    fn install_with_bridge(log: &mut Vec<u8>, plan: Option<&u8>, bridge: i32) {
        assert_eq!((plan,bridge), (Some(&7),31));
        log.push(5);
    }
    fn install_jni(engine: &mut Vec<u8>, plan: Option<&u8>, vm: bool, env: &Log, measurer: bool) -> bool {
        INSTALL_BODY
    }

    struct Trial;
    fn load(plan: bool, _: u64, _: Box<()>, _: ()) -> Result<(Vec<u8>,u8),String> {
        if !plan { return Err("unreadable plan".into()); }
        Ok((Vec::new(),7))
    }
    impl Trial {
        fn finish_boot(engine: Vec<u8>, _: (), _: (), kept: Option<&[u8]>, ibc: Option<Vec<u8>>) -> Result<Self,String> {
            assert_eq!(engine, [5]);
            assert_eq!(kept,Some(&b"kept"[..]));
            assert_eq!(ibc.unwrap(), b"ibc");
            Ok(Self)
        }
        fn run(plan: bool, vm: bool, env: &Log, measurer: bool) -> Result<Self,String> {
            let (session_id, viewport, insets, measure) = (1, (), (), ());
            let (kept,ibc) = (Some(&b"kept"[..]),Some(b"ibc".to_vec()));
            BOOT_BODY
        }
    }

    #[test]
    fn tier2_jni_completion_order() {
        for plan in [false,true] {
            for object in [false,true] {
                for allow in [false,true] {
                    let log = Log::default();
                    let result = Trial::run(plan,allow,&log,object);
                    let mut events = log.into_inner();
                    assert_eq!(result.is_ok(), plan && object && allow);
                    if !plan {
                        assert!(events.is_empty());
                    } else if object {
                        assert_eq!(events,[1,2,3,4]);
                    } else {
                        assert_eq!(events,[1,2]);
                    }
                    if result.is_ok() { events.push(5); }
                    events.push(0);
                    if let Err(message) = result { events.extend(message.as_bytes()); }
                    CAPTURE_BOOT
                }
            }
        }
    }
}
