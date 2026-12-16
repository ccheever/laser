        let hosted=s.layer.hosted();
        let hosted_extent=hosted.then_some([width,height]);
        let source=s.drawable_loan().0;
        let flags=s.pacing.pacer().is_some() as u64 | ((s.window_size.is_some() as u64)<<1);
        let mut fits=false;
        drive(50,hosted as u64,flags,|op| {
            match op {
                50 => if let (NextDrawable::Paced(pending),Some(pixels))=(&s.source,hosted_extent) {
                    fits=pending.matches(pixels)?;
                },
                51 => s.check_size()?,
                52 => set_pixel_size(s.layer.raw().unwrap(),[width,height])?,
                53 => s.pacing.pacer().unwrap().shared.retire(hosted_extent)?,
                54 => s.window_size=Some(window::WindowSize::request(&s.layer,[width,height])?),
                55 => {
                    gm_surface::gm_surface_resize(&mut s.state,width,height).unwrap();
                    let held=std::mem::take(&mut s.source);
                    s.submitted();
                    #[cfg(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions))]
                    let stale={s.stale=keeps; keeps};
                    #[cfg(not(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions)))]
                    let stale=false;
                    if gm_surfaces::gm_surfaces_keep(hosted,source,fits,stale).unwrap() {
                        s.source=held;
                    }
                    s.snapshot=None;
                    #[cfg(exact_world_snapshot)]
                    { s.offscreen_target=None; }
                }
                _ => unreachable!()
            }
            Ok(0)
        })
    }
