// Feed the public wire API the same generated patches in both executables.
// Compare the retained state on failure too, including a committed first row.
use exact_kernel_style::{
    style::relative::wire,
    wire::codec::{Reader, Writer},
    *,
};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};

struct Input(u64);
impl Input {
    fn next(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % u64::from(n)) as u32
    }
    fn value(&mut self, bytes: &mut Vec<u8>, unit: u8) {
        bytes.push(0);
        bytes.extend(((self.next(8192) as f64) / 16.).to_le_bytes());
        bytes.push(unit);
    }
    fn tree(&mut self, bytes: &mut Vec<u8>, depth: u32) {
        if depth == 0 {
            self.value(bytes, 128);
            return;
        }
        let tag = [2, 6, 7, 8][self.next(4) as usize];
        bytes.push(tag);
        if tag == 8 {
            bytes.push(1);
            self.value(bytes, 2);
            bytes.push(1);
        } else {
            bytes.push(2);
        }
        self.tree(bytes, depth - 1);
        if tag == 8 {
            bytes.push(1)
        }
        let unit = [1, 2, 2, 3, 5, 128][self.next(6) as usize];
        self.value(bytes, unit);
    }
    fn patch(&mut self, i: u32) -> Vec<u8> {
        let both = self.next(2) == 0;
        let mut bytes = vec![if both { 2 } else { 1 }, 0];
        let last = if both || self.next(2) == 0 {
            StyleId::LineHeight
        } else {
            StyleId::FontSize
        };
        if both {
            bytes.extend(StyleId::FontSize.bit().to_le_bytes());
            bytes.push(1);
            bytes.extend(2f32.to_le_bytes());
        }
        let start = bytes.len();
        bytes.extend(last.bit().to_le_bytes());
        bytes.push(7);
        let depth = 1 + self.next(4);
        self.tree(&mut bytes, depth);
        if i < 256 {
            bytes[start + 5] = i as u8
        } else {
            match self.next(12) {
                0 => bytes.truncate(self.next(bytes.len() as u32) as usize),
                1 => {
                    let j = self.next(bytes.len() as u32);
                    bytes[j as usize] ^= 1 << self.next(8)
                }
                2 => bytes[start] = StyleId::FontSize.bit() as u8,
                3 => bytes[start + 5] = self.next(256) as u8,
                4 => bytes.extend([255, 0, 1]),
                _ => (),
            }
        }
        bytes
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap();
    let path = args.next().unwrap();
    let mut out = (mode == "stock").then(|| BufWriter::new(File::create(&path).unwrap()));
    let mut input = (mode == "integrated").then(|| BufReader::new(File::open(&path).unwrap()));
    let mut rng = Input(390317);
    let mut counts = [0usize; 3];
    for i in 0..1_000_000 {
        let bytes = rng.patch(i);
        let mut style = StyleProps::default();
        style.mask.set(StyleId::FontSize);
        style.mask.set(StyleId::LineHeight);
        let mut reader = Reader::new(&bytes);
        let answer = wire::decode(&mut style, &mut reader);
        let mut writer = Writer::new();
        wire::encode(&style.relative, &mut writer);
        let retained = writer.as_slice();
        counts[if answer.is_ok() {
            0
        } else if retained == [0, 0] {
            1
        } else {
            2
        }] += 1;
        let mut record = format!("{answer:?} {} ", reader.position()).into_bytes();
        record.extend(retained);
        if let Some(ref mut file) = out {
            file.write_all(&(record.len() as u32).to_le_bytes())
                .unwrap();
            file.write_all(&record).unwrap();
        } else {
            let file = input.as_mut().unwrap();
            let mut size = [0; 4];
            file.read_exact(&mut size).unwrap();
            let mut stock = vec![0; u32::from_le_bytes(size) as usize];
            file.read_exact(&mut stock).unwrap();
            assert_eq!(stock, record, "patch {i} {bytes:?}");
        }
    }
    if let Some(mut file) = out {
        file.flush().unwrap()
    }
    if let Some(mut file) = input {
        assert_eq!(file.read(&mut [0]).unwrap(), 0)
    }
    println!("{counts:?}");
}
