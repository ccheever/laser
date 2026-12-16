            let mut pairs = [0; 2 * CHUNK as usize];
            let n = chunk.bands.len() as u32;
            let result = k::rc_spatial_filter(&chunk.bands, n, a, b, offset, planes.words(), &mut pairs).unwrap();
            assert_ne!(result, 0);
            self.filter_step(result >> 32, 0, 0);
            for pair in pairs[..2 * (result as u32 - 1) as usize].chunks_exact(2) {
                self.emit(&mut output, (pair[0], pair[1]));
            }
