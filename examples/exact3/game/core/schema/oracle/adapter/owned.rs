    if crate::gc::gc_engine_write(op, key.list.is_some(), key.list.map_or(0, |l| l.0),
        C::LIST.0, w.hier.fault(HierFault::DoorIgnoresKey)).unwrap() {
        return;
    }
    let (owner, cap) = match w.schema.owner(C::LIST) {
        Owner::Core => (0, ""),
        Owner::Capability(name) => (1, name),
        Owner::None => (2, ""),
    };
    let name = type_name::<C>();
    let mut dst = vec![0; name.len() + cap.len() + 256];
    let len = crate::gc::gc_engine_denial(owner, name.as_bytes(), cap.as_bytes(), &mut dst).unwrap();
    panic!("{}", std::str::from_utf8(&dst[..len as usize]).unwrap());
