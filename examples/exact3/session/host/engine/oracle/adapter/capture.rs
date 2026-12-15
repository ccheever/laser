use std::os::unix::ffi::OsStrExt;
#[derive(Clone)]
struct Capture {
    index: Vec<u64>,
    bytes: Vec<u8>,
}
impl Capture {
    fn new() -> Self {
        Self {
            index: vec![0; 2],
            bytes: Vec::new(),
        }
    }
    fn push(&mut self, path: &Path, body: &[u8]) -> Result<(), String> {
        let path = path.as_os_str().as_bytes();
        let limit = || "launch capture exceeds storage limit".to_owned();
        let size = |n: usize| u32::try_from(n).map_err(|_| limit());
        let need = k::se_capture_need(
            &self.index,
            size(self.bytes.len())?,
            size(path.len())?,
            size(body.len())?,
        )
        .unwrap();
        if need == u64::MAX {
            return Err(limit());
        }
        let (cells, capacity) = ((need >> 32) as usize, need as u32 as usize);
        self.index
            .try_reserve(cells - self.index.len())
            .map_err(|e| e.to_string())?;
        self.bytes
            .try_reserve(capacity - self.bytes.len())
            .map_err(|e| e.to_string())?;
        self.index.resize(cells, 0);
        self.bytes.resize(capacity, 0);
        k::se_capture(&mut self.index, &mut self.bytes, path, body)
            .unwrap()
            .then_some(())
            .ok_or_else(limit)
    }
    fn get(&self, i: u32, path: bool) -> &[u8] {
        let span = k::se_slice(&self.index, i, path).unwrap();
        let start = (span >> 32) as usize;
        &self.bytes[start..start + span as u32 as usize]
    }
    fn path(&self, i: u32) -> &Path {
        Path::new(std::ffi::OsStr::from_bytes(self.get(i, true)))
    }
}
