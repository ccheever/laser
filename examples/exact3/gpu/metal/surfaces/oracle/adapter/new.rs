        let mut chosen=None;
        let mut retained=None;
        surface::drive(5,0,0,|op| {
            match op {
                5 => chosen=Some(ffi::native("choose the host layer's device",|| {
                    MTLCreateSystemDefaultDevice().map(|device| {
                        let adapter=identity(&device);
                        (device,adapter)
                    })
                })?.ok_or("no default Metal device; fix: use a Metal-capable display")?),
                6 => retained=Some(ffi::native("retain the host's backing layer",||ffi::Layer::new(layer.retain(),true))?),
                7 => surface::configure_view_layer(retained.as_ref().unwrap().on_main(main),main,&chosen.as_ref().unwrap().0)?,
                _ => unreachable!()
            }
            Ok(0)
        })?;
        let (device,adapter)=chosen.unwrap();
        Ok(Self{layer:retained.unwrap(),device,adapter})
    }
