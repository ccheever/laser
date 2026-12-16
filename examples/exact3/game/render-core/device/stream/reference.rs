// The renderer starts each trial at the same nonzero handle index.
// Every arm stages the same shader registrations in a fresh generation.
include!("binding/module.rs");
use exact_gpu_device::{ByteRange, Capabilities, Command, Frame, Handle, ShaderKey};
use std::{hint::black_box, mem::size_of, time::Instant};

const GENERATION: u32 = 91;
const START: u32 = 17;

struct Shader {
    text: Vec<u8>,
    key: Vec<u8>,
    force: bool,
}
fn inputs(n: usize, width: usize, mode: usize) -> Vec<Shader> {
    (0..n)
        .map(|i| {
            let text = (0..width + i % 5)
                .map(|j| b'A' + ((i + j) % 26) as u8)
                .collect();
            let key = if mode == 0 || (mode == 2 && i % 3 == 0) {
                vec![]
            } else {
                (0..32).map(|j| (i * 73 + j * 151) as u8).collect()
            };
            Shader {
                text,
                key,
                force: mode == 2 && i % 3 == 2,
            }
        })
        .collect()
}

fn shipping(input: &[Shader]) -> Frame {
    let mut frame = Frame {
        commands: vec![],
        bytes: vec![],
    };
    for (i, s) in input.iter().enumerate() {
        let h = Handle::new(START + i as u32, GENERATION);
        let caps = Capabilities::default();
        if !s.force && !s.key.is_empty() {
            frame.commands.push(Command::CreateBakedShaderModule(
                h,
                ShaderKey(s.key.as_slice().try_into().unwrap()),
                caps,
            ));
        } else {
            let range = ByteRange {
                offset: frame.bytes.len() as u32,
                length: s.text.len() as u32,
            };
            frame.bytes.extend_from_slice(&s.text);
            frame
                .commands
                .push(Command::CreateShaderModule(h, range, caps));
        }
    }
    frame
}

fn wire(frame: &Frame, live: bool) -> Vec<u8> {
    if !live {
        return exact_gpu_device::encode(frame);
    }
    let mut out = vec![];
    frame.encode_live(&mut out);
    out
}

struct Work {
    handles: GdHandles,
    stream: GdStream,
    rows: Vec<GdHandleSlot>,
    commands: Vec<u8>,
    bytes: Vec<u8>,
    out: Vec<u8>,
}
impl Work {
    fn new(n: usize, commands: usize, bytes: usize) -> Self {
        Self {
            handles: GdHandles {
                generation: GENERATION,
                next: START,
                used: 0,
                staged: 0,
            },
            stream: GdStream::default(),
            rows: vec![GdHandleSlot::default(); n + n / 3 + 1],
            commands: vec![0; commands],
            bytes: vec![0; bytes],
            out: vec![0; 32 + commands + bytes],
        }
    }
    fn reset(&mut self) {
        self.rows.fill(GdHandleSlot::default());
        self.handles = GdHandles {
            generation: GENERATION,
            next: START,
            used: 0,
            staged: 0,
        };
        self.stream = GdStream::default();
    }
    fn k(&mut self, input: &[Shader], live: bool) {
        self.reset();
        let mut shader = GdHandle::default();
        for s in input {
            assert_eq!(
                rc_module_push(
                    &mut self.handles,
                    &mut self.rows,
                    &mut self.stream,
                    &mut self.commands,
                    &mut self.bytes,
                    &s.text,
                    &s.key,
                    s.force,
                    &mut shader
                )
                .unwrap(),
                0
            );
        }
        assert_eq!(
            rc_module_frame(
                &mut self.stream,
                &self.commands,
                &self.bytes,
                &mut self.out,
                live
            )
            .unwrap(),
            0
        );
        assert!(
            rc_module_decide(&mut self.handles, &mut self.rows, &mut self.stream, true).unwrap()
        );
    }

    // Same fixed byte capacities and staged open-addressed handle table as K.
    fn append(&mut self, s: &Shader) -> Result<(), u32> {
        if self.stream.finished != 0 {
            return Err(115);
        }
        if !matches!(s.key.len(), 0 | 32) || self.stream.commands == u64::MAX {
            return Err(114);
        }
        let baked = !s.force && s.key.len() == 32;
        let len = if baked { 0 } else { s.text.len() };
        let a = self.stream.arena as usize;
        let c = self.stream.used as usize;
        let used = if baked { 48 } else { 24 };
        let index = self.handles.next;
        if a + len > self.bytes.len() {
            return Err(113);
        }
        if index == u32::MAX {
            return Err(114);
        }
        if c + used > self.commands.len() {
            return Err(112);
        }
        let n = self.rows.len();
        if n == 0 {
            return Err(112);
        }
        let mut i = ((index as u64 * 2654435761 + 4 * 40503) % n as u64) as usize;
        let mut empty = None;
        for _ in 0..n {
            let slot = self.rows[i];
            if slot.state == 0 {
                empty = Some(i);
                break;
            }
            if slot.kind == 4 && slot.index == index {
                return Err(41);
            }
            i = (i + 1) % n;
        }
        if self.handles.used as usize >= n - n / 4 {
            return Err(112);
        }
        self.rows[empty.ok_or(112u32)?] = GdHandleSlot {
            state: 3,
            kind: 4,
            index,
            value: index,
        };
        let dst = &mut self.commands[c..c + used];
        dst[..4].copy_from_slice(&(if baked { 28u32 } else { 4u32 }).to_le_bytes());
        dst[4..8].copy_from_slice(&index.to_le_bytes());
        dst[8..12].copy_from_slice(&self.handles.generation.to_le_bytes());
        if baked {
            dst[12..44].copy_from_slice(&s.key)
        } else {
            dst[12..16].copy_from_slice(&self.stream.arena.to_le_bytes());
            dst[16..20].copy_from_slice(&(len as u32).to_le_bytes());
            self.bytes[a..a + len].copy_from_slice(&s.text);
        }
        dst[used - 4..].fill(0);
        self.handles.used += 1;
        self.handles.staged += 1;
        self.handles.next += 1;
        self.stream.commands += 1;
        self.stream.arena += len as u32;
        self.stream.used += used as u32;
        Ok(())
    }

    fn matched(&mut self, input: &[Shader], live: bool) {
        self.reset();
        for s in input {
            self.append(s).unwrap()
        }
        let c = self.stream.used as usize;
        let a = self.stream.arena as usize;
        let out = &mut self.out;
        out[..4].copy_from_slice(b"EGPU");
        out[4..8].copy_from_slice(&(5u32 | ((live as u32) << 31)).to_le_bytes());
        out[8..16].copy_from_slice(&self.stream.commands.to_le_bytes());
        out[16..16 + c].copy_from_slice(&self.commands[..c]);
        out[16 + c..24 + c].copy_from_slice(&(a as u64).to_le_bytes());
        out[24 + c..24 + c + a].copy_from_slice(&self.bytes[..a]);
        let end = 24 + c + if live { 0 } else { a };
        let sum = out[..end].iter().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ *b as u64).wrapping_mul(0x100000001b3)
        });
        out[24 + c + a..].copy_from_slice(&sum.to_le_bytes());
        self.stream.finished = 1;
        for row in &mut self.rows {
            if row.state == 3 {
                row.state = 1
            }
        }
        self.handles.staged = 0;
    }
}

fn trial(n: usize, width: usize, mode: usize, live: bool, bench: bool) {
    let input = inputs(n, width, mode);
    let frame = shipping(&input);
    let oracle = wire(&frame, live);
    let c = oracle.len() - 32 - frame.bytes.len();
    let a = frame.bytes.len();
    let mut k = Work::new(n, c, a);
    let mut rust = Work::new(n, c, a);
    k.k(&input, live);
    rust.matched(&input, live);
    assert_eq!(k.out, oracle);
    assert_eq!(rust.out, oracle);
    assert_eq!(k.rows, rust.rows);
    assert_eq!(k.stream, rust.stream);
    assert_eq!(k.handles, rust.handles);
    assert_eq!(k.commands, rust.commands);
    assert_eq!(k.bytes, frame.bytes);
    let id = format!("{n}-{width}-{mode}-{}", live as u8);
    if !bench {
        std::fs::write(format!("frames/{id}.bin"), &oracle).unwrap();
        println!("{id} {} {c} {a}", oracle.len());
        return;
    }
    let held = k.rows.len() * size_of::<GdHandleSlot>() + c + a + oracle.len() + size_of::<Work>();
    let ship = frame.commands.capacity() * size_of::<Command>()
        + frame.bytes.capacity()
        + oracle.capacity()
        + size_of::<Frame>()
        + size_of::<Vec<u8>>();
    println!("capacity {id} {held} {ship} {}", oracle.len());
    let repeats = if width < 500 { 350 } else { 50 };
    let orders = [
        [0, 1, 2],
        [2, 1, 0],
        [1, 0, 2],
        [2, 0, 1],
        [0, 2, 1],
        [1, 2, 0],
    ];
    for i in 0..33 {
        let mut times = [0u128; 3];
        for j in orders[i % 6] {
            let start = Instant::now();
            for _ in 0..repeats {
                match j {
                    0 => {
                        k.k(black_box(&input), live);
                        black_box(&k);
                    }
                    1 => {
                        rust.matched(black_box(&input), live);
                        black_box(&rust);
                    }
                    _ => {
                        black_box(wire(&shipping(black_box(&input)), live));
                    }
                }
            }
            times[j] = start.elapsed().as_nanos() / repeats;
        }
        assert_eq!(k.out, oracle);
        assert_eq!(rust.out, oracle);
        if i >= 3 {
            println!("sample {id} {} {} {}", times[0], times[1], times[2]);
        }
    }
}
include!("profile.rs");

fn main() {
    if std::env::args().nth(1).as_deref() == Some("profile") {
        return profile();
    }
    let bench = std::env::args().nth(1).as_deref() == Some("bench");
    if bench {
        for (width, mode, live) in [(128, 1, false), (4096, 0, true), (256, 2, false)] {
            trial(64, width, mode, live, true);
        }
    } else {
        for n in [0, 1, 2, 7, 64] {
            for width in [0, 1, 255, 4096] {
                for mode in 0..3 {
                    for live in [false, true] {
                        trial(n, width, mode, live, false);
                    }
                }
            }
        }
    }
}
