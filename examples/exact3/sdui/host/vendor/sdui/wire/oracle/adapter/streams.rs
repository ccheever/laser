use super::*;
pub fn encode_stream_frame(b: &[u8]) -> Vec<u8> {
    encode_stream([b])
}
pub fn encode_stream<'a>(frames: impl IntoIterator<Item = &'a [u8]>) -> Vec<u8> {
    let mut dst = vec![];
    let mut c = k::SwIO::default();
    for f in frames {
        dst.resize(dst.len() + f.len() + 4, 0);
        ok(k::sw_stream_frame(&mut dst, &mut c, f, whole(f)).unwrap()).unwrap()
    }
    dst
}
pub struct StreamDecoder(k::SwStream, Vec<u8>);
pub struct PushStreamDecoder(StreamDecoder);
impl StreamDecoder {
    pub fn new(p: Profile) -> Self {
        Self(k::sw_stream_new(p as u32).unwrap(), vec![])
    }
    pub fn with_max_stream_bytes(mut self, n: usize) -> Self {
        k::sw_limit(&mut self.0, n as _).unwrap();
        self
    }
    pub fn frames_decoded(&self) -> usize {
        self.0.frames as _
    }
    pub fn saw_done(&self) -> bool {
        self.0.done
    }
    pub fn finish(&mut self) -> Res<()> {
        ok(k::sw_finish(&mut self.0).unwrap())
    }
    pub fn push(&mut self, b: &[u8]) -> Res<Vec<(Frame, Vec<u8>)>> {
        Ok(self.chunk(b)?.frames)
    }
    fn chunk(&mut self, b: &[u8]) -> Res<PushChunkOutput> {
        let store = k::sw_needs_storage(&self.0, b).unwrap();
        let n = if store {
            self.0.filled as usize + b.len()
        } else {
            0
        };
        let mut raw = vec![0; n];
        let mut words = vec![0; if store { n * 2 + 32 } else { 0 }];
        if store {
            self.1.resize(self.0.max_frame as usize, 0);
        }
        let o = k::sw_push(&mut self.0, b, &mut self.1, &mut raw, &mut words).unwrap();
        ok(o.err)?;
        let mut w = &words[..];
        let mut r = &raw[..];
        let mut frames = vec![];
        for _ in 0..o.frames {
            let (m, h) = (w[0] as usize, w[1] as usize + 2);
            let bytes = r[..m].to_vec();
            frames.push((Read::new(&bytes, &w[2..h]).frame(), bytes));
            r = &r[m..];
            w = &w[h..]
        }
        Ok(PushChunkOutput {
            frames,
            keepalives: o.pings as usize,
        })
    }
}
impl Default for PushStreamDecoder {
    fn default() -> Self {
        Self::new()
    }
}
impl PushStreamDecoder {
    pub fn new() -> Self {
        Self(StreamDecoder(k::sw_stream_new(2).unwrap(), vec![]))
    }
    pub fn with_max_frame_bytes(mut self, n: usize) -> Self {
        k::sw_limit(&mut self.0 .0, n as _).unwrap();
        self
    }
    pub fn frames_decoded(&self) -> u64 {
        self.0 .0.frames
    }
    pub fn keepalives_received(&self) -> u64 {
        self.0 .0.pings
    }
    pub fn reset(&mut self) {
        k::sw_reset(&mut self.0 .0).unwrap();
    }
    pub fn push(&mut self, b: &[u8]) -> Res<PushChunkOutput> {
        self.0.chunk(b)
    }
}
