    let mut job = [0; 3];
    let mut builder = std::ptr::null_mut();
    let mut stream = std::ptr::null_mut();
    let mut state = None;
    let mut raw = std::ptr::null();
    let mut rc = 0;
    let mut present = false;
    loop {
        match crate::k::as_step(&mut job, rc, present).unwrap() {
            1 => {
                rc = unsafe { AAudio_createStreamBuilder(&mut builder) };
                present = !builder.is_null();
            }
            2 => {
                let s = Arc::new(CallbackState {
                    pull: pull.clone(),
                    disconnected: AtomicBool::new(false),
                    sample_rate: AtomicU32::new(0),
                    wake: wake.clone(),
                });
                raw = Arc::into_raw(s.clone());
                state = Some(s);
                let a = crate::k::as_config().unwrap().to_le_bytes().map(i32::from);
                // SAFETY: K issues configure only after successful creation.
                // Keep raw live until failed open or joined close.
                unsafe {
                    AAudioStreamBuilder_setDirection(builder, a[0]);
                    AAudioStreamBuilder_setChannelCount(builder, a[1]);
                    AAudioStreamBuilder_setFormat(builder, a[2]);
                    AAudioStreamBuilder_setSharingMode(builder, a[3]);
                    AAudioStreamBuilder_setPerformanceMode(builder, a[4]);
                    AAudioStreamBuilder_setUsage(builder, a[5]);
                    AAudioStreamBuilder_setContentType(builder, a[6]);
                    AAudioStreamBuilder_setDataCallback(builder, data_callback, raw as *mut c_void);
                    AAudioStreamBuilder_setErrorCallback(builder, error_callback, raw as *mut c_void);
                    rc = AAudioStreamBuilder_openStream(builder, &mut stream);
                }
                present = !stream.is_null();
            }
            3 => unsafe { AAudioStreamBuilder_delete(builder); },
            4 => rc = unsafe { AAudioStream_getSampleRate(stream) },
            5 => {
                let state = state.unwrap();
                state.sample_rate.store(job[2], Ordering::Release);
                return Ok(Box::new(AAudioOutputStream {
                    stream, state, raw_user_data: raw, sample_rate_hz: job[2], job,
                }));
            }
            6 => unsafe { AAudioStream_close(stream); },
            7 => unsafe { drop(Arc::from_raw(raw)); },
            8 => return Err(Refusal(match job[1] {
                1 => format!("AAudio_createStreamBuilder failed ({rc})"),
                2 => format!("AAudioStreamBuilder_openStream failed ({rc})"),
                3 => format!("AAudioStream_getSampleRate returned invalid rate ({rc})"),
                _ => unreachable!(),
            })),
            _ => unreachable!(),
        }
    }
}
