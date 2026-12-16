#[derive(Default)]
struct ImageState {
    pool: Vec<u8>,
    rows: Vec<u32>,
}
fn strings(bytes: &[u8]) -> Vec<String> {
    let mut rest = bytes;
    let mut result = vec![];
    while !rest.is_empty() {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        result.push(String::from_utf8(rest[4..4 + n].to_vec()).unwrap());
        rest = &rest[4 + n..];
    }
    result
}
impl ImageTable {
    fn event(&self, tag: u8, src: &str, payload: &[u8]) -> Vec<u8> {
        let mut state = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let at = state.pool.len();
        state
            .pool
            .extend(u32::try_from(5 + src.len() + payload.len()).expect("image event too large").to_le_bytes());
        state.pool.push(tag);
        state.pool.extend((u32::try_from(src.len()).expect("length exceeds u32")).to_le_bytes());
        state.pool.extend(src.as_bytes());
        state.pool.extend(payload);
        let mut next = [0; 2];
        let mut rows = vec![0; state.rows.len() + 12 + 3 * (payload.len() / 8)];
        let mut pool = vec![0; state.pool.len() + 64];
        let mut dst = vec![0; state.pool.len() + 64];
        loop {
            let n = port_canvas::ffi::canvas_image_resume(
                &state.pool,
                u32::try_from(at).expect("image pool too large"),
                &state.rows,
                &mut rows,
                &mut pool,
                &mut dst,
                &mut next,
            )
            .unwrap();
            if n > 0 {
                rows.truncate(next[0] as usize);
                pool.truncate(next[1] as usize);
                *state = ImageState { rows, pool };
                dst.truncate(n as usize);
                return dst.split_off(4);
            }
            pool.resize({ assert!(pool.len() < u32::MAX as usize, "output reaches the 2^32-1 element K slice limit"); (pool.len() * 2).min(u32::MAX as usize) }, 0);
            dst.resize({ assert!(dst.len() < u32::MAX as usize, "output reaches the 2^32-1 element K slice limit"); (dst.len() * 2).min(u32::MAX as usize) }, 0);
        }
    }
}
impl Images for ImageTable {
    fn size(&self, canvas: u64, src: &str) -> Option<(u32, u32)> {
        let bytes = self.event(0, src, &canvas.to_le_bytes());
        (!bytes.is_empty()).then(|| {
            (
                u32::from_le_bytes(bytes[..4].try_into().unwrap()),
                u32::from_le_bytes(bytes[4..].try_into().unwrap()),
            )
        })
    }
    fn take_requests(&self) -> Vec<String> {
        strings(&self.event(1, "", &[]))
    }
    fn pending(&self) -> bool {
        self.event(2, "", &[])[0] != 0
    }
    fn answer(&self, src: &str, result: Result<(u32, u32), String>, also: &[u64]) -> Vec<u64> {
        let mut data = vec![];
        let tag = match result {
            Ok((w, h)) => {
                data.extend(w.to_le_bytes());
                data.extend(h.to_le_bytes());
                3
            }
            Err(msg) => {
                data.extend((u32::try_from(msg.len()).expect("length exceeds u32")).to_le_bytes());
                data.extend(msg.as_bytes());
                4
            }
        };
        for id in also {
            data.extend(id.to_le_bytes());
        }
        self.event(tag, src, &data)
            .chunks_exact(8)
            .map(|v| u64::from_le_bytes(v.try_into().unwrap()))
            .collect()
    }
    fn broken(&self, canvas: u64) -> Vec<String> {
        strings(&self.event(5, "", &canvas.to_le_bytes()))
    }
    fn release(&self, src: &str) {
        self.event(6, src, &[]);
    }
}
