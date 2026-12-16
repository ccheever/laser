            let mut q = [
                result.is_err() as u64,
                result.err().unwrap_or_default().as_raw() as u32 as u64,
                fence.is_some() as u64, 0, 0,
            ];
            let enqueued = match bridge::gv_present_queued(&mut q).unwrap() {
                0 => Queued::Yes,
                1 => Queued::No,
                2 => Queued::Unknown,
                _ => unreachable!(),
            };
            image.fence_pending = q[3] != 0;
            if q[4] != 0 {
