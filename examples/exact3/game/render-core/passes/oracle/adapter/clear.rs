        let row = k::RcClearKey {
            format: key.0 as u32,
            samples: key.1 as u32,
            depth: key.2 as u8,
        };
        let (keys, uniforms) = self.clear.as_ref().map_or((&[][..], 0), |clear| {
            (clear.keys.as_slice(), clear.uniforms.len() as u64)
        });
        let request = k::rc_clear_request(keys, row, pass.try_into().unwrap(), uniforms).unwrap();
        if request.create != 0 {
            let handle = self.make_clear(gpu, w, key);
            let clear = self.clear.as_mut().unwrap();
            clear.keys.push(Default::default());
            assert!(k::rc_clear_commit(&mut clear.keys, row, request,
                clear.pipelines.len().try_into().unwrap()).unwrap());
            clear.pipelines.push(handle);
        }
        let clear = self.clear.as_mut().expect("pixel clear prepared");
        let pipeline = clear.pipelines[request.index as usize];
        for _ in 0..request.buffers {
