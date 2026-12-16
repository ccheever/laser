// Exercise the component consumers with valid UTF-8 as well as
// malformed bodies. Compare bytes and full errors one case at a time.
use exact_kernel_style::{
    Dimension, StyleId, style,
    wire::codec::{Reader, Writer},
};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
struct Gen(u64);
impl Gen {
    fn choose(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % limit
    }
    fn vary(&mut self, b: &mut Vec<u8>) {
        match self.choose(7) {
            0 => b.truncate(self.choose(b.len() + 1)),
            1 | 2 => {
                let i = self.choose(b.len());
                b[i] = self.choose(256) as u8;
            }
            3 => b.push(self.choose(256) as u8),
            4 => b[..4].copy_from_slice(&[0, 0, 0, 1]),
            _ => (),
        }
    }
}
fn main() {
    style::link_segments();
    let path = std::env::var("WIRE_ANSWERS").unwrap();
    let mut output =
        std::env::var_os("WIRE_RECORD").map(|_| BufWriter::new(File::create(&path).unwrap()));
    let mut input = output
        .is_none()
        .then(|| BufReader::new(File::open(path).unwrap()));
    let mut seed = Gen(387712);
    let mut sizes = [0u64; 5];
    let mut answer = Vec::new();
    let mut want = Vec::new();
    let mut source = Writer::new();
    source.dimension(Dimension::parse_calc("max(5%, 7px)").unwrap());
    let mut done = 0;
    for i in 0..1_000_000 {
        for k in 0..5 {
            let mut w = Writer::new();
            if k == 0 {
                let choices = [
                    "auto",
                    "minmax(2px, 1fr)",
                    "repeat(2, auto)",
                    "[a] 20% [b]",
                    "none",
                    "",
                    "repeat(10001, 1fr)",
                    "[",
                ];
                w.string(choices[seed.choose(choices.len())]);
            } else if k == 1 {
                let choices = [
                    "auto",
                    "span 10001",
                    "0 / 1",
                    "-4 / span 1",
                    "rail / auto",
                    "\\31 foo / 2",
                    "x / span 10000",
                    "",
                    "span",
                ];
                w.string(choices[seed.choose(choices.len())]);
            } else if k < 4 {
                if k == 3 {
                    w.u8(1);
                }
                let colors = [
                    (3, "-exact-platform-color(red)"),
                    (3, "-exact-platform-color(web LinkText, blue)"),
                    (4, "color(display-p3 1 0 0)"),
                    (4, "oklab(50% 0 0)"),
                    (4, "red"),
                    (4, "light-dark(red, blue)"),
                    (6, "color(--unknown 0 0 0)"),
                    (3, "bad"),
                    (4, ""),
                ];
                let (tag, value) = colors[seed.choose(colors.len())];
                w.u8(tag);
                w.string(value);
            } else {
                w.bytes(source.as_slice());
            }
            let mut bytes = w.into_vec();
            seed.vary(&mut bytes);
            let mut r = Reader::new(&bytes);
            let mut encoded = Writer::new();
            let status = match k {
                0 => r.tracks().map(|v| encoded.tracks(&v)),
                1 => r.placement().map(|v| encoded.placement(&v)),
                2 => r.color_value().map(|v| encoded.color_value(v)),
                3 => r.optional_color().map(|v| encoded.optional_color(v)),
                _ => r
                    .dimension(StyleId::Width, true)
                    .map(|v| encoded.dimension(v)),
            };
            answer.clear();
            answer.extend((r.position() as u32).to_le_bytes());
            answer.push(status.is_ok() as u8);
            if let Err(e) = status {
                write!(&mut answer, "{e:?}").unwrap();
            } else {
                sizes[k] += 1;
                answer.extend(encoded.as_slice());
            }
            if let Some(out) = output.as_mut() {
                out.write_all(&(answer.len() as u32).to_le_bytes()).unwrap();
                out.write_all(&answer).unwrap();
            }
            if let Some(m) = input.as_mut() {
                let mut n = [0; 4];
                m.read_exact(&mut n).unwrap();
                want.resize(u32::from_le_bytes(n) as usize, 0);
                m.read_exact(&mut want).unwrap();
                assert_eq!(want, answer, "case {i} operation {k} bytes {bytes:?}");
            }
        }
        done += 1;
    }
    if let Some(out) = output.as_mut() {
        out.flush().unwrap();
    }
    if let Some(m) = input.as_mut() {
        assert_eq!(m.read(&mut [0]).unwrap(), 0);
    }
    println!("{done} {sizes:?}");
}
