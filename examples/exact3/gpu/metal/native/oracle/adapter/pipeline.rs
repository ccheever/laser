    // The registered completion owns a live destination. Only the channel
    // send inside that destination can observe a disconnected receiver.
    let delivery = Delivery::open(4);
    let complete = block2::RcBlock::new(
        move |state: *mut ProtocolObject<dyn MTLRenderPipelineState>,
              error: *mut objc2_foundation::NSError| {
            let result = pipeline_result(state, error);
            match delivery.finish(result.is_ok(), 0) {
                6 => deliver(Ok(result.unwrap())),
                3 => deliver(Err(result.unwrap_err())),
                0 => drop(result),
                _ => unreachable!(),
            }
        },
    );
