// Adapt the vendored md_request word stream to borrowed segments.
use super::k as md;
struct Fields(String, usize);
impl Fields {
    fn byte(&mut self) -> u8 {
        let c = self.0.as_bytes()[self.1];
        self.1 += 1;
        c
    }
    fn end(&mut self) -> bool {
        if self.0.as_bytes()[self.1] == b';' {
            self.1 += 1;
            true
        } else {
            false
        }
    }
    fn n(&mut self) -> usize {
        let start = self.1;
        while self.byte() != b':' {}
        self.0[start..self.1 - 1].parse().unwrap()
    }
    fn text(&mut self) -> String {
        let n = self.n();
        self.1 += n;
        self.0[self.1 - n..self.1].into()
    }
    fn part<'a>(&mut self, s: &'a str) -> &'a str {
        let at = self.n();
        &s[at..at + self.n()]
    }
}
fn word(w: &[u8], i: usize) -> usize {
    u32::from_le_bytes(w[4 * i..4 * i + 4].try_into().unwrap()) as usize
}
fn dispatch(op: u32, s: &str) -> Fields {
    let mut size = (8192 + 128 * super::width(s.len()) as usize).min(1 << 20);
    loop {
        let mut w = vec![0; super::width(size * 4) as usize];
        match md::md_request(op, 0, u32::MAX, s.as_bytes(), b"", b"", b"", 0, &mut w).unwrap() {
            0 => {
                return Fields(
                    String::from_utf8(
                        w[4 * word(&w, 2)..4 * word(&w, 0)]
                            .chunks_exact(4)
                            .map(|c| {
                                u8::try_from(u32::from_le_bytes(c.try_into().unwrap())).unwrap()
                            })
                            .collect(),
                    )
                    .unwrap(),
                    0,
                )
            }
            1 => size *= 2,
            e => panic!("markdown status {e}"),
        }
    }
}
pub fn segments(s: &str) -> Vec<(u8, String, String)> {
    let mut d = dispatch(5, s);
    let mut v = vec![];
    while d.1 < d.0.len() {
        let tag = d.byte();
        let (x, y) = match tag {
            b'T' => ("", d.part(s).to_string()),
            b'F' | b'W' => {
                let l = d.part(s);
                let body = d.part(s);
                d.n();
                (l, body.into())
            }
            b'I' | b'V' => {
                let c = d.part(s);
                let p = d.n();
                let src = if p == u32::MAX as usize {
                    d.text()
                } else {
                    s[p..p + d.n()].into()
                };
                (c, src)
            }
            b'E' => {
                let c = d.part(s);
                d.text();
                d.text();
                let url = d.text();
                d.text();
                d.text();
                (c, url)
            }
            b'A' => {
                let mut cells = String::new();
                while !d.end() {
                    while !d.end() {
                        let plain = dispatch(3, d.part(s)).0;
                        cells.push_str(&plain);
                        cells.push('\0')
                    }
                    cells.push('\n')
                }
                ("", cells)
            }
            _ => unreachable!(),
        };
        v.push((tag, x.to_owned(), y))
    }
    v
}
pub fn links(s: &str) -> Vec<(String, String)> {
    let mut d = dispatch(7, s);
    let mut v = vec![];
    while !d.end() {
        let text = d.text();
        for _ in 0..8 {
            d.n();
        }
        let href = d.text();
        // md_request encodes a missing source range as one minus sign.
        if d.0.as_bytes()[d.1] == b'-' {
            d.1 += 1;
        } else {
            d.n();
            d.n();
        }
        if !d.end() {
            d.n(); // role
            for _ in 0..9 {
                d.text();
            }
            assert!(d.end());
        }
        v.push((text, href))
    }
    v
}
