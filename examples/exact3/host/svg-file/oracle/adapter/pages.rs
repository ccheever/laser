// The source owns each deferred payload. Only the XML tape and the
// offsets within it must fit one K slice. A page may end inside UTF-8.
const PAGE: usize = 16 * 1024 * 1024;
struct Pages<'a> {
    tape: std::borrow::Cow<'a, [u8]>,
    offsets: Vec<u32>,
    payloads: Vec<&'a [u8]>,
}
impl<'a> Pages<'a> {
    fn new(input: &'a [u8], header: bool) -> Result<Self, Error> {
        Self::with_page(input, header, PAGE)
    }

    fn with_page(input: &'a [u8], header: bool, page: usize) -> Result<Self, Error> {
        Self::collect(input, header, false, page)
    }

    fn collect(input: &'a [u8], header: bool, sniff: bool, page: usize) -> Result<Self, Error> {
        let mut pages = Self {
            tape: std::borrow::Cow::Borrowed(input),
            offsets: vec![],
            payloads: vec![],
        };
        if input.len() <= page {
            return Ok(pages);
        }
        let mut s = input;
        let mut q = [0; 8];
        let mut tape = Vec::new();
        while !s.is_empty() {
            let chunk = &s[..page.min(s.len())];
            let rc = ffi::svg_page(chunk, chunk.len() == s.len(), header, sniff, &mut q).unwrap();
            let (consumed, keep) = (q[0] as usize, q[1] as usize);
            assert!(rc <= 2 && consumed != 0 && keep <= consumed);
            // The root reader repeats the 4096-byte sniff. Preserve that
            // prefix exactly, including an incomplete UTF-8 scalar.
            let keep = if header && tape.len() < 4096 {
                consumed
            } else {
                keep
            };
            let at = u32::try_from(tape.len() + keep)
                .map_err(|_| Error::at(1, "SVG XML tape exceeds the u32 buffer range"))?;
            tape.extend_from_slice(&chunk[..keep]);
            if rc == 1 {
                pages.offsets.push(at);
                pages.payloads.push(&chunk[keep..consumed]);
            }
            if rc == 2 {
                break;
            }
            s = &s[consumed..];
        }
        pages.tape = std::borrow::Cow::Owned(tape);
        Ok(pages)
    }

    fn relocate(&mut self, data: &[u8], rows: &[u32]) {
        if !self.offsets.is_empty() {
            assert!(ffi::svg_relocate(&self.tape, data, rows, &mut self.offsets).unwrap());
        }
    }

    fn value<'b>(&self, data: &'b [u8], start: u32, end: u32) -> std::borrow::Cow<'b, str> {
        let span = if self.offsets.is_empty() {
            0
        } else {
            ffi::svg_portions(&self.offsets, start, end).unwrap()
        };
        let mut a = start as usize;
        let last = end as usize;
        let (lo, hi) = (span as u32 as usize, (span >> 32) as usize);
        if lo == hi {
            return std::borrow::Cow::Borrowed(std::str::from_utf8(&data[a..last]).unwrap());
        }
        let mut result = Vec::new();
        for i in lo..hi {
            let b = self.offsets[i] as usize;
            result.extend_from_slice(&data[a..b]);
            result.extend_from_slice(self.payloads[i]);
            a = b;
        }
        result.extend_from_slice(&data[a..last]);
        std::borrow::Cow::Owned(String::from_utf8(result).unwrap())
    }
}
