// Compare individual fields, including signed zero. The only canonical
// representation used here is one bit pattern per NaN class.
use exact_canvas::list::{Op, Writer};
use exact_canvas_painter as stock;
use exact_gpu_painter::*;
use k_painter as port;
mod float_inputs;
use float_inputs::{EDGES, SEED};

fn bits(x: f32) -> u32 {
    if x.is_nan() {
        f32::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
#[derive(Default)]
struct Totals {
    calls: u64,
    refused: u64,
    commands: u64,
    values: u64,
    shaded: u64,
    pixels: u64,
}

struct Case<'a> {
    i: usize,
    call: usize,
    record: &'a [u8],
}
impl Case<'_> {
    #[cold]
    fn fail(&self, detail: std::fmt::Arguments) -> ! {
        panic!(
            "float case {} call {} {detail} input {:02x?}",
            self.i, self.call, self.record
        )
    }
    fn floats<const N: usize>(&self, t: &mut Totals, at: &str, a: [f32; N], b: [f32; N]) {
        t.values += N as u64;
        if a.map(bits) != b.map(bits) {
            self.fail(format_args!(
                "{at} Rust {:08x?} K {:08x?}",
                a.map(bits),
                b.map(bits)
            ))
        }
    }
    fn path(&self, t: &mut Totals, a: &Path, b: &Path) {
        if a.verbs().len() != b.verbs().len() {
            self.fail(format_args!(
                "path length {} vs {}",
                a.verbs().len(),
                b.verbs().len()
            ))
        }
        use PathVerb::*;
        for (u, v) in a.verbs().iter().zip(b.verbs()) {
            match (u, v) {
                (Move(x), Move(y)) | (Line(x), Line(y)) => self.floats(t, "path", *x, *y),
                (Close, Close) => (),
                _ => self.fail(format_args!("unexpected flattened verbs {u:?} {v:?}")),
            }
        }
    }
    fn ink(&self, t: &mut Totals, a: &Ink, b: &Ink) {
        match (a, b) {
            (Ink::Floored(a), Ink::Floored(b)) if a == b => (),
            (Ink::Solid(a), Ink::Solid(b)) => self.floats(t, "solid", *a, *b),
            (Ink::Shaded(a), Ink::Shaded(b)) => {
                t.shaded += 1;
                let canvas = (0..9).flat_map(|y| (0..7).map(move |x| (x, y)));
                for (x, y) in canvas.chain([
                    (u32::MAX, u32::MAX),
                    (1 << 24, 3),
                    ((1 << 24) + 1, 1),
                    (0, u32::MAX),
                ]) {
                    let l = a.sample(x, y).map(bits);
                    let r = b.sample(x, y).map(bits);
                    if l != r {
                        self.fail(format_args!("sample ({x},{y}) Rust {l:08x?} K {r:08x?}"))
                    }
                    t.pixels += 1;
                    t.values += 4;
                }
            }
            _ => self.fail(format_args!("inks {a:?} {b:?}")),
        }
    }
    fn result(
        &self,
        t: &mut Totals,
        a: Result<PaintList, stock::CanvasError>,
        b: Result<PaintList, port::CanvasError>,
    ) {
        t.calls += 1;
        let (a, b) = match (a, b) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(x), Err(y)) if format!("{x:?} {x}") == format!("{y:?} {y}") => {
                t.refused += 1;
                return;
            }
            (a, b) => self.fail(format_args!("result Rust {a:?} K {b:?}")),
        };
        if a.0.len() != b.0.len() {
            self.fail(format_args!("commands {} vs {}", a.0.len(), b.0.len()))
        }
        use PainterCommand::*;
        for (u, v) in a.0.iter().zip(&b.0) {
            t.commands += 1;
            match (u, v) {
                (Save, Save) | (Restore, Restore) => (),
                (
                    Clip {
                        path: p,
                        rule: r,
                        transform: m,
                    },
                    Clip {
                        path: q,
                        rule: s,
                        transform: n,
                    },
                ) if r == s => {
                    self.path(t, p, q);
                    self.floats(t, "clip", m.0, n.0);
                }
                (
                    Draw {
                        path: p,
                        ink: a,
                        rule: r,
                        op: o,
                    },
                    Draw {
                        path: q,
                        ink: b,
                        rule: s,
                        op: w,
                    },
                ) if r == s && o == w => {
                    self.path(t, p, q);
                    self.ink(t, a, b);
                }
                (
                    Blurred {
                        path: p,
                        ink: a,
                        rule: r,
                        sigma: x,
                    },
                    Blurred {
                        path: q,
                        ink: b,
                        rule: s,
                        sigma: y,
                    },
                ) if r == s => {
                    self.path(t, p, q);
                    self.ink(t, a, b);
                    self.floats(t, "sigma", [*x], [*y]);
                }
                _ => self.fail(format_args!("commands {u:?} {v:?}")),
            }
        }
    }
}
fn main() {
    let mut s = SEED;
    let slots = float_inputs::slots();
    let mut seen = vec![0u16; slots.len()];
    let mut t = Totals::default();
    let mut next = Writer::new();
    next.op(Op::FillRect, &[0., 0., 4., 2.]);
    let next = next.finish();
    let mut inputs = 0;
    for i in 0..1_000_000 {
        let bytes = if i % 5 == 0 {
            let n = i / 5;
            let j = n % slots.len();
            let (op, k) = slots[j];
            let cycle = n / slots.len();
            let v = if cycle < EDGES.len() {
                seen[j] |= 1 << cycle;
                EDGES[cycle]
            } else {
                float_inputs::value(&mut s)
            };
            float_inputs::one(op, k, v)
        } else {
            float_inputs::mixed(i - i / 5 - 1, &mut s)
        };
        macro_rules! context {
            ($p:ident) => {{
                let mut c = $p::Context::new([7, 9]).unwrap();
                c.add_image(
                    "s",
                    $p::Image {
                        width: 2,
                        height: 2,
                        pixels: vec![[9, 8, 7, 255], [0, 255, 0, 255], [0, 0, 255, 255], [0; 4]],
                    },
                )
                .unwrap();
                c
            }};
        }
        let mut a = context!(stock);
        let mut b = context!(port);
        for (call, buf) in [&bytes[..], &next[..]].into_iter().enumerate() {
            Case {
                i,
                call,
                record: &bytes,
            }
            .result(&mut t, a.translate(&[buf]), b.translate(&[buf]));
        }
        inputs += 1;
    }
    assert!(seen.iter().all(|&mask| mask == (1 << EDGES.len()) - 1));
    println!(
        "{SEED:x} {inputs} {} {} {} {} {} {} {} {}",
        seen.len(),
        EDGES.len(),
        t.calls,
        t.refused,
        t.commands,
        t.values,
        t.shaded,
        t.pixels
    );
}
