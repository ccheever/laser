// Seeded grammar differential. Two separate binaries use the same generator.
// Compare length-delimited results in order, without storing a million buffers.
use exact_game_audio::*;
use exact_game_core::{Cue, CueKey, Outbound, Tick};
use std::io::{BufReader, BufWriter, Read, Write};
use std::process::{Command, Stdio};

struct Gen(u64);
impl Gen {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    fn word(&mut self, v: &mut Vec<u8>) {
        v.extend(self.next().to_le_bytes())
    }
    fn float(&mut self, v: &mut Vec<u8>) {
        let x = match self.next() % 14 {
            0 => 0,
            1 => 0x80000000,
            2 => 1,
            3 => 0x7f800000,
            4 => 0xff800000,
            5 => 0x7fc00000,
            6 => 0x7f7fffff,
            7 => 1f32.to_bits(),
            8 => 0.5f32.to_bits(),
            _ => self.next(),
        };
        v.extend(x.to_le_bytes())
    }
    fn mutate(&mut self, v: &mut Vec<u8>) {
        let at = self.next() as usize % v.len();
        match self.next() % 12 {
            0 => v.truncate(at),
            1 => v.push(self.next() as u8),
            2 => v[at] ^= 1 << (self.next() % 8),
            3 if at + 4 <= v.len() => v[at..at + 4].fill(255),
            4 => v[at] = self.next() as u8,
            5 => v[at..].fill(0),
            _ => (),
        }
    }
    fn point(&mut self, v: &mut Vec<u8>) {
        let placed = (self.next() % 2) as u8;
        v.push(placed);
        if placed != 0 {
            for _ in 0..3 {
                self.float(v)
            }
        }
    }
    fn track(&mut self, v: &mut Vec<u8>) {
        self.float(v);
        self.float(v);
        for _ in 0..3 {
            self.word(v)
        }
        let tag = (self.next() % 6) as u8;
        if self.next() % 2 == 0 {
            v.push(tag)
        } else {
            v.push(tag | 128);
            let phase = if self.next() % 5 == 0 {
                0
            } else {
                self.next() as u16
            };
            v.extend(phase.to_le_bytes())
        }
    }
    fn batch(&mut self, i: u32) -> Vec<u8> {
        let mut v = 1u32.to_le_bytes().to_vec();
        self.word(&mut v);
        self.word(&mut v);
        let rate = [1, 7, 999, 48000, 4_000_000_000, u32::MAX][self.next() as usize % 6];
        v.extend(rate.to_le_bytes());
        v.extend(rate.min(60).to_le_bytes());
        self.word(&mut v);
        self.word(&mut v);
        let count = 1 + self.next() % 3;
        v.extend(count.to_le_bytes());
        for j in 0..count {
            self.word(&mut v);
            self.word(&mut v);
            let offset = if self.next() % 8 == 0 { self.next() } else { 0 };
            v.extend(if i < 256 { 0u32 } else { offset }.to_le_bytes());
            let tag = if i < 256 && j == 0 {
                i as u8
            } else {
                (self.next() % 9) as u8
            };
            v.push(tag);
            match tag {
                0 => {
                    for _ in 0..4 {
                        self.word(&mut v)
                    }
                    let placed = self.next() % 2;
                    v.push(placed as u8);
                    if placed != 0 {
                        self.word(&mut v);
                        self.word(&mut v)
                    }
                    for _ in 0..7 {
                        self.word(&mut v)
                    }
                    self.point(&mut v);
                }
                1..=3 => {
                    v.extend((self.next() % 2).to_le_bytes());
                    self.word(&mut v);
                    self.word(&mut v);
                    if tag != 3 {
                        for _ in 0..4 {
                            self.word(&mut v)
                        }
                        self.track(&mut v);
                        self.track(&mut v);
                        self.point(&mut v)
                    }
                }
                5 => {
                    for _ in 0..3 {
                        self.word(&mut v)
                    }
                }
                6 => {
                    for _ in 0..7 {
                        self.float(&mut v)
                    }
                }
                _ => (),
            }
        }
        if i >= 256 {
            self.mutate(&mut v)
        }
        v
    }
    fn name(&mut self, v: &mut Vec<u8>) {
        let bytes: &[u8] = match self.next() % 12 {
            0 => b"",
            1 => b"master",
            2 => b"\xff",
            3 => b"\xc0\x80",
            4 => b"\0\r\n\x1f",
            5 => "🎵".as_bytes(),
            6 => b"\xed\xa0\x80",
            _ => b"clip",
        };
        v.extend((bytes.len() as u32).to_le_bytes());
        v.extend(bytes)
    }
    fn bank(&mut self, i: u32) -> Vec<u8> {
        let mut v = Vec::new();
        let buses = if i < 256 { 0 } else { self.next() % 3 };
        v.extend(buses.to_le_bytes());
        for _ in 0..buses {
            self.name(&mut v)
        }
        let count = 1 + self.next() % 2;
        v.extend(count.to_le_bytes());
        for j in 0..count {
            if i < 256 {
                v.extend(0u32.to_le_bytes())
            } else {
                self.name(&mut v)
            }
            if i >= 256 && self.next() % 3 == 0 {
                v.push(6);
                self.float(&mut v);
                self.float(&mut v)
            }
            if i >= 256 && self.next() % 3 == 0 {
                v.push(7);
                v.push((self.next() % 4) as u8);
                self.float(&mut v);
                self.float(&mut v);
                v.extend(0u32.to_le_bytes())
            }
            let tag = if i < 256 && j == 0 {
                i as u8
            } else {
                (self.next() % 6) as u8
            };
            v.push(tag);
            if tag == 0 {
                v.push((self.next() % 2) as u8);
                self.word(&mut v);
                let n = self.next() % 18;
                v.extend(n.to_le_bytes());
                for _ in 0..n {
                    v.push(self.next() as u8)
                }
            } else if self.next() % 2 == 0 {
                if tag != 5 {
                    v.extend(440f32.to_le_bytes())
                }
                for x in [0.1f32, 0., 0., 1., 0.] {
                    v.extend(x.to_le_bytes())
                }
            } else {
                for _ in 0..if tag == 5 { 5 } else { 6 } {
                    self.float(&mut v)
                }
            }
        }
        if i >= 256 {
            self.mutate(&mut v)
        }
        v
    }
}
fn part(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    out.extend(bytes);
}
fn answers(i: u32, wire: &[u8], bank: &[u8], payload: &[u8], counts: &mut [u64; 7]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut reuse = Batch {
        history: 6,
        rate: 44100,
        hz: 5,
        first: 77,
        commands: vec![AudioCommand::at(Tick(4), AudioKind::History)],
    };
    let seed = [
        Fault::AcceptTrailing,
        Fault::AcceptZeroPhase,
        Fault::AcceptAnyOffset,
    ][i as usize % 3];
    let into = decode_into(wire, &mut reuse);
    part(&mut out, &encode(&reuse));
    for (j, result) in [decode(wire), into.map(|_| reuse), decode_seeded(wire, seed)]
        .into_iter()
        .enumerate()
    {
        match result {
            Ok(b) => {
                counts[j] += 1;
                out.push(1);
                part(&mut out, &encode(&b))
            }
            Err(e) => {
                out.push(0);
                part(&mut out, format!("{e:?}").as_bytes())
            }
        }
    }
    for (j, result) in [
        Audio::decode(bank),
        Audio::decode_plain(bank),
        Audio::decode_seeded(bank, Fault::DecodeDropsHeard),
    ]
    .into_iter()
    .enumerate()
    {
        match result {
            Ok(b) => {
                counts[3 + j] += 1;
                out.push(1);
                part(&mut out, &b.encode())
            }
            Err(e) => {
                out.push(0);
                part(&mut out, format!("{} {e}", e.code()).as_bytes());
                let mut receipt = Receipt::default();
                receipt.write(&e);
                part(&mut out, &receipt.bytes)
            }
        }
    }
    let key = CueKey {
        tick: Tick(i as u64),
        kind: PLAY.id,
        source: None,
        n: i,
    };
    let cue = Cue {
        key,
        payload: payload.to_vec(),
    };
    let d = if i % 2 == 0 {
        Outbound::Cue(cue)
    } else {
        Outbound::Replayed(cue)
    };
    match std::panic::catch_unwind(|| Commands::from_delivery([&d])) {
        Ok(commands) => {
            counts[6] += 1;
            out.push(1);
            part(
                &mut out,
                &encode(&Batch {
                    commands,
                    ..Default::default()
                }),
            )
        }
        Err(err) => {
            out.push(0);
            let msg = err
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| err.downcast_ref::<&str>().copied())
                .unwrap();
            part(&mut out, msg.as_bytes())
        }
    }
    out
}
fn main() {
    let mut args = std::env::args().skip(1);
    let n: u32 = args.next().unwrap().parse().unwrap();
    let mut stock = args.next().map(|p| {
        Command::new(p)
            .arg(n.to_string())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap()
    });
    let mut input = stock
        .as_mut()
        .map(|c| BufReader::new(c.stdout.take().unwrap()));
    let mut output = BufWriter::new(std::io::stdout().lock());
    std::panic::set_hook(Box::new(|_| {}));
    let mut g = Gen(0x21638fc4);
    let mut counts = [0u64; 7];
    let mut expected = Vec::new();
    for i in 0..n {
        let mut wire = g.batch(i);
        let mut bank = g.bank(i);
        // Maximum wire lengths are refused before allocating the payload.
        match i {
            256 => {
                wire.truncate(32);
                wire[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
                bank = u32::MAX.to_le_bytes().to_vec();
            }
            257 => {
                wire.truncate(32);
                wire[28..32].fill(0);
                bank = vec![0; 8];
            }
            258 => bank = vec![1, 0, 0, 0, 255, 255, 255, 255],
            259 => bank = vec![0, 0, 0, 0, 1, 0, 0, 0, 255, 255, 255, 255],
            _ => {}
        }
        let mut payload = Vec::new();
        for _ in 0..6 {
            g.word(&mut payload)
        }
        g.point(&mut payload);
        if i < 256 {
            payload[24] = i as u8
        } else if i % 32 == 0 {
            g.mutate(&mut payload)
        }
        let actual = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            answers(i, &wire, &bank, &payload, &mut counts)
        }));
        let result = actual.unwrap_or_else(|_| {
            eprintln!("unexpected panic at {i}: {wire:02x?} {bank:02x?} {payload:02x?}");
            std::process::exit(2)
        });
        if let Some(reader) = input.as_mut() {
            let mut len = [0u8; 4];
            reader.read_exact(&mut len).unwrap();
            expected.resize(u32::from_le_bytes(len) as usize, 0);
            reader.read_exact(&mut expected).unwrap();
            if expected != result {
                eprintln!("first differing input {i} wire={wire:02x?} bank={bank:02x?} cue={payload:02x?}");
                eprintln!("stock={expected:02x?}\noverlay={result:02x?}");
                std::process::exit(1)
            }
        } else {
            output
                .write_all(&u32::try_from(result.len()).unwrap().to_le_bytes())
                .unwrap();
            output.write_all(&result).unwrap();
        }
    }
    if let Some(mut child) = stock {
        if !child.wait().unwrap().success() {
            std::process::exit(1)
        }
        for (name, ok) in [
            "decode",
            "decode_into",
            "decode_seeded",
            "Audio::decode",
            "Audio::decode_plain",
            "Audio::decode_seeded",
            "Commands::from_delivery",
        ]
        .iter()
        .zip(counts)
        {
            writeln!(output, "{name} {n} {ok} {}", u64::from(n) - ok).unwrap();
        }
    }
}
