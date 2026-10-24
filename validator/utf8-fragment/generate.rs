//! [inferred] Deterministic corpus; Rust's standard library supplies every answer.
//! @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — differential evidence beside the future proof.
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;

struct Generator {
    out: BufWriter<File>,
    seed: u64,
    groups: [usize; 3],
    valid: usize,
    invalid: usize,
}

impl Generator {
    fn next(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }

    fn case(&mut self, group: usize, bytes: &[u8]) -> io::Result<()> {
        let valid = std::str::from_utf8(bytes).is_ok();
        self.groups[group] += 1;
        if valid {
            self.valid += 1;
        } else {
            self.invalid += 1;
        }
        // Repeat identical logical content with zero, FF, and arbitrary padding.
        for pattern in 0..3 {
            let mut padding = [0; 64];
            for b in &mut padding {
                *b = match pattern {
                    0 => 0,
                    1 => 255,
                    _ => self.next() as u8,
                };
            }
            self.out.write_all(&[group as u8])?;
            self.out.write_all(&(bytes.len() as u32).to_le_bytes())?;
            self.out.write_all(&[u8::from(valid)])?;
            self.out.write_all(&padding)?;
            self.out.write_all(bytes)?;
        }
        Ok(())
    }

    fn valid_bytes(&mut self, n: usize) -> Vec<u8> {
        let alphabet = [
            'a',
            '\0',
            '\u{7f}',
            '\u{80}',
            'é',
            '\u{7ff}',
            '\u{800}',
            '\u{d7ff}',
            '\u{e000}',
            '\u{ffff}',
            '\u{10000}',
            '🦀',
            '\u{10ffff}',
        ];
        let mut bytes = Vec::with_capacity(n);
        while bytes.len() < n {
            let c = alphabet[self.next() as usize % alphabet.len()];
            let mut buf = [0; 4];
            let encoded = c.encode_utf8(&mut buf).as_bytes();
            if bytes.len() + encoded.len() <= n {
                bytes.extend_from_slice(encoded);
            } else {
                bytes.push(b'a');
            }
        }
        bytes
    }
}

fn main() -> io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("utf8-fragment/raw/cases.bin"));
    fs::create_dir_all(path.parent().unwrap())?;
    let mut g = Generator {
        out: BufWriter::new(File::create(&path)?),
        seed: 0x51ca_fe08,
        groups: [0; 3],
        valid: 0,
        invalid: 0,
    };
    g.out.write_all(b"U8FRAG01")?;
    for n in 0..=200 {
        g.case(0, &vec![b'a'; n])?;
        let valid = g.valid_bytes(n);
        g.case(0, &valid)?;
        // Every position, hence every residue class mod 16 and 64, at every n.
        for pos in 0..n {
            let mut bytes = vec![b'a'; n];
            bytes[pos] = [0x80, 0xbf, 0xc0, 0xc1, 0xf5, 0xff, 0xe0, 0xf0][pos % 8];
            g.case(0, &bytes)?;
        }
    }
    // All four sequence widths and endpoint classes, both sides of a block edge.
    // This is explicitly not an enumeration of all 2^32 four-byte strings.
    let mut sequences: Vec<Vec<u8>> = (0..=255).map(|b| vec![b]).collect();
    for a in [0xc0, 0xc1, 0xc2, 0xdf, 0xe0] {
        for b in [0x7f, 0x80, 0xbf, 0xc0] {
            sequences.push(vec![a, b]);
        }
    }
    for a in [0xe0, 0xe1, 0xec, 0xed, 0xee, 0xef] {
        for b in [0x7f, 0x80, 0x9f, 0xa0, 0xbf, 0xc0] {
            for c in [0x7f, 0x80, 0xbf, 0xc0] {
                sequences.push(vec![a, b, c]);
            }
        }
    }
    for a in [0xf0, 0xf1, 0xf3, 0xf4, 0xf5, 0xf7] {
        for b in [0x7f, 0x80, 0x8f, 0x90, 0xbf, 0xc0] {
            for c in [0x7f, 0x80, 0xbf, 0xc0] {
                for d in [0x7f, 0x80, 0xbf, 0xc0] {
                    sequences.push(vec![a, b, c, d]);
                }
            }
        }
    }
    for offset in (60..=68).chain(124..=132) {
        for seq in &sequences {
            let mut bytes = vec![b'a'; offset];
            bytes.extend_from_slice(seq);
            g.case(1, &bytes)?; // End-of-input immediately after sequence.
            bytes.extend_from_slice(&[b'a'; 8]);
            g.case(1, &bytes)?; // Sequence embedded inside logical input.
        }
        for seq in [
            vec![0xc2, 0x80],
            vec![0xe0, 0xa0, 0x80],
            vec![0xed, 0x9f, 0xbf],
            vec![0xf0, 0x90, 0x80, 0x80],
            vec![0xf4, 0x8f, 0xbf, 0xbf],
        ] {
            for take in 1..seq.len() {
                let mut bytes = vec![b'a'; offset];
                bytes.extend_from_slice(&seq[..take]);
                g.case(1, &bytes)?;
            }
        }
    }
    for trial in 0..20_000 {
        let n = g.next() as usize % 513;
        let mut bytes = match trial % 4 {
            0 => (0..n).map(|_| g.next() as u8).collect(),
            1 => (0..n).map(|_| (g.next() as u8) & 127).collect(),
            _ => g.valid_bytes(n),
        };
        if trial % 4 == 3 && n > 0 {
            let pos = g.next() as usize % n;
            bytes[pos] = g.next() as u8;
        }
        g.case(2, &bytes)?;
    }
    g.out.flush()?;
    println!("generated {:?}: lengths={}, boundaries={}, random={}; logical={} (valid={}, invalid={}); records={}; seed=0x51cafe08",
        path, g.groups[0], g.groups[1], g.groups[2], g.valid + g.invalid,
        g.valid, g.invalid, 3 * (g.valid + g.invalid));
    Ok(())
}
