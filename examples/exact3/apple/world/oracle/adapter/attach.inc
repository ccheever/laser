        let kind=match window {AppleWindow::Host(_)=>1,AppleWindow::Standalone=>2,AppleWindow::Headless=>0};
        let mut op=0;
        let mut error=None;
        loop {
            op=crate::k::aw_attach(op,kind,cfg!(exact_world_snapshot),error.is_some()).unwrap();
            let result=match op {
                1 => {
                    let AppleWindow::Host(layer)=window else {unreachable!()};
                    d.attach_host_layer(SURFACE,layer,pixels,true)
                }
                2 => d.attach_metal_layer(SURFACE,objc2_quartz_core::CAMetalLayer::new(),
                    exact_gpu_metal::MetalSurfaceConfig{width:pixels[0],height:pixels[1],
                        format:exact_gpu_metal::WINDOW_FORMAT,allows_next_drawable_timeout:true}),
                3 => self.executor.attach_and_pace(d,SURFACE).map(|_|()),
                #[cfg(exact_world_snapshot)]
                4 => d.set_surface_snapshot_sink(SURFACE,self.status.snapshot_sink.clone()),
                5 => return Ok(SURFACE),
                6 => return Err(Refusal(aw_host_error(true))),
                7 => return Err(Refusal(error.take().unwrap())),
                _ => unreachable!(),
            };
            error=result.err();
        }
