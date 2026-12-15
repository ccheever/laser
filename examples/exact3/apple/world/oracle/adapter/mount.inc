        let mut op=crate::k::aw_mount_next(0,true,true).unwrap();
        let mut wake_fn=Some(wake_fn);
        let mut store=Some(store);
        let mut failure=None;
        let mut mounted=None;
        loop {
            match op {
                1=>failure=host.set_pixel_size(pixels,main).err(),
                2=>match WorldSession::start_row(row,crate::AppleWindow::Host(host.clone()),facts,
                        wake_fn.take().unwrap(),store.take().unwrap()) {
                    Ok(session)=>mounted=Some(session),
                    Err(why)=>failure=Some(why),
                },
                3=>return Box::into_raw(Box::new(ExactWorldHandle{inner:HandleInner::Live{
                    session:mounted.unwrap(),host_layer:Some(host),_wake:wake,
                }})),
                4=>{
                    let _=host.release();
                    return ExactWorldHandle::ended(failure.unwrap(),wake);
                }
                _=>unreachable!(),
            }
            op=crate::k::aw_mount_next(op,true,failure.is_none()).unwrap();
        }
