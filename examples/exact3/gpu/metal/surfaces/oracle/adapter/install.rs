                let mut host=None;
                surface::drive(11,installed as u64,0,|op| {
                    match op {
                        11=>host=Some(HostLayer::new(&metal,main)?),
                        12=>ffi::native("pin the layer's contents",||ffi::pin_contents(&metal))?,
                        13=>ffi::native("remove the window's layer",||ffi::remove_from_view(&metal))?,
                        _=>unreachable!()
                    }
                    Ok(0)
                }).inspect_err(|_| {
                    if let Some(host)=host.take() {drop(WindowLayer{host,installed});}
                })?;
                Ok(WindowLayer{host:host.unwrap(),installed})
