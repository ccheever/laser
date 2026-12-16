    fn encode(&self, w: &mut exact_game_data::Writer) {
        let mut block = [0; 4096];
        let mut start = 0;
        loop {
            let next = k::p3_mesh_write(&self.store, start, &mut block).unwrap();
            w.raw(&block[..next.count as usize]);
            if (next.count as usize) < block.len() { return; }
            start = next.start;
        }
    }

    fn decode(r: &mut exact_game_data::Reader) -> Result<Self, exact_game_data::DecodeError> {
        use exact_game_data::DecodeError;
        let base = r.position();
        let mut state = k::P3MeshInput::default();
        let mut block = [0; 1024];
        let mut src = vec![0, 0];
        loop {
            let at = r.position();
            let bytes = r.rest();
            let fragment = &bytes[..bytes.len().min(4 * block.len())];
            let code = k::p3_mesh_read(fragment, bytes.len() as u64, &mut block, &mut state).unwrap();
            r.take(state.taken as usize)?;
            let at = at + state.error as usize;
            match code {
                1 => return Err(DecodeError::End { at }),
                2 => return Err(DecodeError::Invalid { at, what: "a count within the bytes" }),
                0 | 8 => src.extend_from_slice(&block[..state.written as usize]),
                _ => panic!("mesh input loan {code}"),
            }
            if code == 0 { break; }
        }
        src[0] = state.vertices;
        src[1] = state.triangles;
        Self::seal_words(src).map_err(|_| DecodeError::Invalid {
            at: base,
            what: "invalid sealed topology",
        })
    }
}
