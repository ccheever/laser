    let mut request = crate::k::AwResize {
        width: pixels[0], height: pixels[1], scale, stage: 0,
    };
    #[cfg(target_vendor = "apple")]
    let marker = host_layer.as_ref().and_then(|_| objc2::MainThreadMarker::new());
    #[cfg(target_vendor = "apple")]
    let (present, main) = (host_layer.is_some(), marker.is_some());
    #[cfg(not(target_vendor = "apple"))]
    let (present, main) = (false, false);
    #[allow(unused_mut)]
    let mut sized = false;
    loop {
        let op = crate::k::aw_resize_request(&mut request, present, main, sized).unwrap();
        let size = [request.width, request.height];
        match op {
            0 => return,
            #[cfg(target_vendor = "apple")]
            1 => sized = host_layer.as_ref().unwrap().set_pixel_size(size, marker.unwrap()).is_ok(),
            2 => { session.resize(size, request.scale); return; }
            _ => unreachable!(),
        }
    }
