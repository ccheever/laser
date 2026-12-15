use ss_bindings::ffi as push_ffi;

struct ChannelReplay {
    ring: [u64; 132],
    frames: BTreeMap<u64, Vec<u8>>,
    overrides: Vec<(u16, ScalarValue)>,
}

impl ChannelReplay {
    fn new() -> Self {
        Self {
            ring: [0; 132],
            frames: BTreeMap::new(),
            overrides: vec![],
        }
    }
    fn reset(&mut self, id: u64, seq: u64) {
        assert!(push_ffi::ss_push_reset(id, seq, &mut self.ring).unwrap());
    }
    fn record(&mut self, seq: u64, bytes: &[u8]) {
        let id = self.ring[3];
        let mut release = [0];
        assert!(push_ffi::ss_push_record(&mut self.ring, id, seq, seq, &mut release).unwrap());
        self.frames.remove(&release[0]);
        self.frames.insert(seq, bytes.to_vec());
    }
    fn replay(
        &self,
        epoch: u64,
        client_epoch: Option<u64>,
        client_id: Option<u64>,
        last: u64,
    ) -> Option<Vec<Vec<u8>>> {
        let mut selected = [0; 64];
        let present = client_epoch.is_some() as u32 + 2 * client_id.is_some() as u32;
        let n = push_ffi::ss_push_replay(
            &self.ring,
            epoch,
            client_epoch.unwrap_or_default(),
            client_id.unwrap_or_default(),
            last,
            present,
            &mut selected,
        )
        .unwrap();
        if n == 65 {
            return None;
        }
        Some(
            selected[..n as usize]
                .iter()
                .map(|x| self.frames[x].clone())
                .collect(),
        )
    }
    fn tape(&self) -> (Vec<u8>, Vec<u64>) {
        let mut pool = vec![];
        let mut tape = vec![];
        for (id, value) in &self.overrides {
            tape.push(*id as u64);
            tape.extend(crate::template::scalar(&mut pool, value));
        }
        (pool, tape)
    }
    fn unpack(pool: &[u8], t: &[u64]) -> Vec<(u16, ScalarValue)> {
        t.chunks_exact(3)
            .map(|row| {
                let v = match row[1] {
                    0 => ScalarValue::Number(f64::from_bits(row[2])),
                    1 => ScalarValue::Bool(row[2] != 0),
                    _ => {
                        let i = row[2] as u32 as usize;
                        ScalarValue::Str(
                            std::str::from_utf8(&pool[i..i + (row[2] >> 32) as usize])
                                .unwrap()
                                .into(),
                        )
                    }
                };
                (row[0] as u16, v)
            })
            .collect()
    }
    fn merge(&mut self, pool: &[u8], words: &[u64]) {
        self.overrides.extend(Self::unpack(pool, words));
        let (pool, t) = self.tape();
        let mut indices = vec![0; 65536];
        let mut dst = vec![0; t.len()];
        let size = push_ffi::ss_push_overrides(&pool, &t, &mut indices, &mut dst).unwrap();
        self.overrides = Self::unpack(&pool, &dst[..size as usize]);
    }
    fn checkpoint(&self) -> Vec<Vec<u8>> {
        let (pool, t) = self.tape();
        let mut buf = vec![0; 128 + t.len() * 16 + pool.len()];
        let r =
            push_ffi::ss_push_checkpoint(self.ring[3], self.ring[2], &pool, &t, &mut buf).unwrap();
        assert_eq!(r as u32, 0);
        let mut rest = &buf[..(r >> 32) as usize];
        let mut frames = vec![];
        while !rest.is_empty() {
            let size = 4 + u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            frames.push(rest[..size].to_vec());
            rest = &rest[size..];
        }
        frames
    }
}
