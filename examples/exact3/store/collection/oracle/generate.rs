#[allow(dead_code)]
mod k {
    include!("k.inc");
}
const N: usize = 1_000_000;
struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick(&mut self, n: usize) -> usize {
        usize::try_from(self.next()).unwrap() % n
    }
    fn word(&mut self) -> String {
        let a = [
            "",
            "\0",
            "\r\n",
            "\u{7f}",
            "ß",
            "🦀",
            "\u{1b}",
            "𝄞\u{0301}",
            "9",
            " ",
        ];
        let x = self.next();
        match self.pick(10) {
            0 => String::new(),
            1 => a[self.pick(a.len())].repeat(self.pick(8)),
            2 => format!("+{x}"),
            _ => format!("{}{x:x}{}", a[self.pick(a.len())], a[self.pick(a.len())]),
        }
    }
    fn alter(&mut self, v: &mut Vec<u8>, i: usize) {
        let p = self.pick(v.len());
        match self.pick(12) {
            0 => v.truncate(p),
            1 => v.extend([i as u8]),
            2 => v[p] ^= 255,
            3 => v[p] = i as u8,
            4 => v[p] = 0,
            5 if p + 4 <= v.len() => v[p..p + 4].fill(255),
            6 => v[p] = 0x80,
            _ => {}
        }
    }
}
