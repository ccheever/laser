// The immutable loan keeps the same input alive across polls. All cursors,
// output pages and charges belong to the generated K session until drop.
pub(crate) struct Scan<'a> {
    owner: scan_k::host::Session,
    input: &'a [u8],
}

impl<'a> Scan<'a> {
    pub(crate) fn begin(
        text: &'a str,
        mode: u32,
        seed: &[u32],
        scheduled: bool,
        steps: u8,
    ) -> Self {
        let input = text.as_bytes();
        let mut owner = scan_k::host::Session::new(1).unwrap();
        owner.create(0).unwrap();
        assert!(owner.begin(0, input, mode, seed, scheduled, steps).unwrap());
        Self { owner, input }
    }

    pub(crate) fn poll(&mut self, reply: bool) -> i32 {
        self.owner.advance(0, self.input, reply, u32::MAX).unwrap()
    }

    pub(crate) fn steps(&mut self) -> u8 {
        self.owner.steps(0).unwrap()
    }

    pub(crate) fn request(&mut self) -> usize {
        self.owner.request(0).unwrap().try_into().unwrap()
    }

    // Only a published job exposes a length. The stack copy converts the
    // K representation into the result Vec required by the Rust signature.
    pub(crate) fn records<T>(mut self, stride: usize, convert: impl Fn(&[u32]) -> T) -> Vec<T> {
        let len = usize::try_from(self.owner.published(0).unwrap()).unwrap();
        let mut result = Vec::with_capacity(len / stride);
        let mut page = [0; 256];
        for start in (0..len).step_by(page.len()) {
            let n = (len - start).min(page.len());
            assert!(self.owner.read(0, start as u32, &mut page[..n]).unwrap());
            result.extend(page[..n].chunks_exact(stride).map(&convert));
        }
        result
    }

    pub(crate) fn offsets(self) -> Vec<usize> {
        self.records(1, |row| row[0] as usize)
    }

    pub(crate) fn synchronous(text: &'a str, mode: u32, seed: &[u32]) -> Self {
        let mut scan = Self::begin(text, mode, seed, false, 0);
        assert_eq!(scan.poll(false), 0);
        scan
    }
}
