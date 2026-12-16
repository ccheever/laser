    let mut apply=Some(apply);
    let mut rollback=Some(rollback);
    drive(70,0,0,|op| {
        match op {
            70=>ffi::native(operation,apply.take().unwrap())?,
            71=>ffi::native("restore layer",rollback.take().unwrap())?,
            _=>unreachable!()
        }
        Ok(0)
    })
}
