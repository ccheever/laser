// Generated geometry inputs against the stock debug crate: every frame
// drawing operation, inner, rectangle arithmetic, snap and the D-pad
// search. Coordinates mix small values, negative sizes and the i32
// limits. A Rust panic is a result: K must refuse exactly there, and
// where Rust answers, K returns the same pixels or value.
use exact_linux::{
    frame::{inner, Clip, Radii},
    remote::nearest,
    Direction, Frame, Picture, Rect,
};
use std::panic::{catch_unwind, AssertUnwindSafe};
mod linux;
#[link(name = "lx", kind = "static")]
unsafe extern "C" {}

struct Gen(u64);
impl Gen {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + self.below((hi - lo + 1) as u64) as i32
    }
    // Mostly small, sometimes far, sometimes at the limits.
    fn coord(&mut self) -> i32 {
        const EDGE: [i32; 10] = [
            i32::MIN,
            i32::MIN + 1,
            i32::MIN + 5,
            -(1 << 30),
            -65536,
            65536,
            1 << 30,
            i32::MAX - 5,
            i32::MAX - 1,
            i32::MAX,
        ];
        match self.below(100) {
            0..=79 => self.range(-30, 30),
            80..=89 => self.range(-300, 300),
            _ => EDGE[self.below(10) as usize],
        }
    }
    fn size(&mut self) -> i32 {
        match self.below(100) {
            0..=69 => self.range(0, 24),
            70..=84 => self.range(-12, -1),
            85..=94 => self.range(0, 400),
            _ => self.coord(),
        }
    }
    fn radius(&mut self) -> i32 {
        match self.below(100) {
            0..=59 => self.range(0, 10),
            60..=74 => self.range(-6, -1),
            75..=89 => self.range(0, 80),
            _ => self.coord(),
        }
    }
    fn rect(&mut self) -> Rect {
        Rect {
            x: self.coord(),
            y: self.coord(),
            w: self.size(),
            h: self.size(),
        }
    }
    fn radii(&mut self) -> Radii {
        if self.below(4) == 0 {
            return [(0, 0); 4];
        }
        std::array::from_fn(|_| (self.radius(), self.radius()))
    }
    fn widths(&mut self) -> [i32; 4] {
        std::array::from_fn(|_| match self.below(10) {
            0..=6 => self.range(0, 6),
            7 => self.range(-4, -1),
            _ => self.coord(),
        })
    }
    fn colour(&mut self) -> u32 {
        let alpha = [0, 255, 128, 1, 254][self.below(5) as usize];
        (self.next() as u32 & 0xffff_ff00) | alpha
    }
    fn clip(&mut self, bounds: Rect) -> Clip {
        let rect = if self.below(3) == 0 { bounds } else { self.rect() };
        let round = (self.below(3) == 0).then(|| (self.rect(), self.radii()));
        Clip { rect, round }
    }
}

fn values(r: Rect) -> [i32; 4] {
    [r.x, r.y, r.w, r.h]
}

// The adapter's argument layout: shape, widths, clip rect, rounded flag, clip shape.
fn pack(clip: Clip, rect: Rect, radii: Radii, widths: [i32; 4]) -> [i32; 33] {
    let mut a = [0; 33];
    let mut shape = |at: usize, r: Rect, c: Radii| {
        a[at..at + 4].copy_from_slice(&values(r));
        for (i, (x, y)) in c.into_iter().enumerate() {
            a[at + 4 + i * 2] = x;
            a[at + 5 + i * 2] = y;
        }
    };
    shape(0, rect, radii);
    if let Some((r, c)) = clip.round {
        shape(21, r, c);
    }
    a[20] = clip.round.is_some() as i32;
    a[12..16].copy_from_slice(&widths);
    a[16..20].copy_from_slice(&values(clip.rect));
    a
}

// A K error (trap, contract violation) is never a valid answer.
fn kc<T>(r: Result<T, linux::LaserError>, what: &str) -> T {
    r.unwrap_or_else(|e| {
        eprintln!("K error in {what}: {e:?}");
        std::process::exit(2)
    })
}

#[derive(Default)]
struct Tally {
    same: u64,
    refused: u64,
}

fn compare<T: PartialEq + std::fmt::Debug>(
    tally: &mut Tally,
    what: &str,
    i: u64,
    rust: Option<T>,
    k: Option<T>,
    input: &dyn Fn() -> String,
) {
    if rust != k {
        eprintln!("first difference: {what} case {i}: {}", input());
        eprintln!("  rust {rust:?}");
        eprintln!("  k    {k:?}");
        std::process::exit(1);
    }
    if rust.is_none() {
        tally.refused += 1;
    } else {
        tally.same += 1;
    }
}

fn draws(g: &mut Gen, count: u64, t: &mut Tally) {
    let pieces = ["", "A", "é", "Aé", "Hi!", "\u{7f}", "~ ", "MW"];
    for i in 0..count {
        let (w, h) = (g.range(0, 24) as u32, g.range(0, 20) as u32);
        let full = (w * h) as usize;
        let len = if g.below(20) == 0 { g.below(full as u64 + 1) as usize } else { full };
        let ground = g.next() as u32 | 0xff00_0000;
        let start = Frame { width: w, height: h, pixels: vec![ground; len] };
        let bounds = Rect { x: 0, y: 0, w: w as i32, h: h as i32 };
        let clip = g.clip(bounds);
        let rect = g.rect();
        let radii = g.radii();
        let widths = g.widths();
        let cols: [u32; 4] = std::array::from_fn(|_| g.colour());
        let op = g.below(5);
        let text = pieces[g.below(pieces.len() as u64) as usize];
        let scale = match g.below(10) {
            0 => g.next() as u32,
            1 => 0,
            _ => g.range(1, 3) as u32,
        };
        let (pw, ph) = (g.range(0, 5) as u32, g.range(0, 5) as u32);
        let mut plen = (pw * ph) as usize;
        if g.below(10) == 0 {
            plen = g.below(30) as usize;
        }
        let picture = Picture {
            width: pw,
            height: ph,
            pixels: (0..plen).map(|_| g.colour()).collect(),
        };
        let rust = catch_unwind(AssertUnwindSafe(|| {
            let mut f = start.clone();
            match op {
                0 => f.fill(rect, radii, clip, cols[0]),
                1 => f.border(rect, radii, widths, cols, clip),
                2 => f.invert(rect, radii, clip),
                3 => f.text(text, rect.x, rect.y, scale, clip, cols[0]),
                _ => f.picture(&picture, rect, clip),
            }
            f.pixels
        }))
        .ok();
        let mut px = start.pixels.clone();
        let ok = match op {
            0..=2 => {
                let w4 = if op == 1 { widths } else { [0; 4] };
                let c = if op == 1 { cols } else { [cols[0]; 4] };
                linux::lx_raster(&mut px, w, h, op as u32, &pack(clip, rect, radii, w4), &c)
            }
            3 => {
                let at = Rect { x: rect.x, y: rect.y, w: 0, h: 0 };
                let args = pack(clip, at, [(0, 0); 4], [0; 4]);
                linux::lx_draw_text(&mut px, w, h, &args, text.as_bytes(), scale as i32, cols[0])
            }
            _ => linux::lx_picture(
                &mut px,
                w,
                h,
                &pack(clip, rect, [(0, 0); 4], [0; 4]),
                &picture.pixels,
                pw,
                ph,
            ),
        };
        let input = || {
            format!(
                "op {op} frame {w}x{h} len {len} rect {rect:?} radii {radii:?} widths {widths:?} \
                 clip {clip:?} colours {cols:x?} text {text:?} scale {scale} picture {pw}x{ph} len {plen}"
            )
        };
        if ok.is_err() {
            eprintln!("draw case {i}: {}", input());
        }
        let k = kc(ok, "draw").then_some(px);
        compare(t, "draw", i, rust, k, &input);
    }
}

fn shapes(g: &mut Gen, count: u64, t: &mut Tally) {
    for i in 0..count {
        let (rect, radii, widths) = (g.rect(), g.radii(), g.widths());
        let rust = catch_unwind(|| inner(rect, radii, widths)).ok();
        let mut a = [0; 12];
        let ok = kc(linux::lx_inner(&pack(Clip::to(rect), rect, radii, widths), &mut a), "linux::lx_inner");
        let k = ok.then(|| {
            (
                Rect { x: a[0], y: a[1], w: a[2], h: a[3] },
                std::array::from_fn::<_, 4, _>(|i| (a[4 + i * 2], a[5 + i * 2])),
            )
        });
        compare(t, "inner", i, rust, k, &|| format!("{rect:?} {radii:?} {widths:?}"));
        let (a, b) = (g.rect(), g.rect());
        let (x, y) = (g.coord(), g.coord());
        let rust = catch_unwind(|| (a.intersect(b), a.inset(values(b)), a.contains(x, y), a.is_empty())).ok();
        let k = (|| {
            let mut i = [0; 4];
            let mut j = [0; 4];
            let s = [a.x, a.y, a.w, a.h, b.x, b.y, b.w, b.h];
            if !kc(linux::lx_rect(&s, false, &mut i), "linux::lx_rect") || !kc(linux::lx_rect(&s, true, &mut j), "linux::lx_rect") {
                return None;
            }
            let c = match kc(linux::lx_contains_status(a.x, a.y, a.w, a.h, x, y), "linux::lx_contains_status") {
                0 => false,
                1 => true,
                _ => return None,
            };
            let r = |v: [i32; 4]| Rect { x: v[0], y: v[1], w: v[2], h: v[3] };
            Some((r(i), r(j), c, kc(linux::lx_empty(a.w, a.h), "linux::lx_empty")))
        })();
        compare(t, "rect", i, rust, k, &|| format!("{a:?} {b:?} {x} {y}"));
        let f: [f32; 4] = std::array::from_fn(|_| match g.below(8) {
            0 => f32::from_bits(g.next() as u32),
            1 => [f32::NAN, f32::INFINITY, -f32::INFINITY, 2147483520.0, -2147483648.0, 2147483648.0][g.below(6) as usize],
            _ => (g.range(-4000, 4000) as f32) / 8.0,
        });
        let rust = catch_unwind(|| Rect::snap(f[0], f[1], f[2], f[3])).ok();
        let mut s = [0; 4];
        let k = kc(linux::lx_snap(f[0], f[1], f[2], f[3], &mut s), "linux::lx_snap")
            .then(|| Rect { x: s[0], y: s[1], w: s[2], h: s[3] });
        compare(t, "snap", i, rust, k, &|| format!("{:x?}", f.map(f32::to_bits)));
    }
}

fn searches(g: &mut Gen, count: u64, t: &mut Tally) {
    let dirs = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];
    for i in 0..count {
        let d = g.below(4) as usize;
        let from = g.rect();
        let stops: Vec<(u32, Rect)> = (0..g.below(6)).map(|_| (g.next() as u32 >> 1, g.rect())).collect();
        let rust = catch_unwind(|| nearest(dirs[d], from, stops.clone())).ok();
        let flat: Vec<i32> = stops.iter().flat_map(|&(id, r)| [id as i32, r.x, r.y, r.w, r.h]).collect();
        let v = kc(linux::lx_nearest(d as u32, from.x, from.y, from.w, from.h, &flat), "linux::lx_nearest");
        let k = match v >> 32 {
            0 => Some(None),
            1 => Some(Some(v as u32)),
            _ => None,
        };
        compare(t, "nearest", i, rust, k, &|| format!("{d} {from:?} {stops:?}"));
    }
}

fn main() {
    let count: u64 = std::env::args().nth(1).map_or(1_000_000, |n| n.parse().unwrap());
    std::panic::set_hook(Box::new(|_| {}));
    let mut g = Gen(0x9e37_79b9_7f4a_7c15);
    let (mut d, mut s, mut n) = (Tally::default(), Tally::default(), Tally::default());
    // An optional second argument runs one group, for fault isolation.
    let only = std::env::args().nth(2).unwrap_or_default();
    let run = |name: &str| only.is_empty() || only == name;
    if run("draw") {
        draws(&mut g, count, &mut d);
    }
    if run("shapes") {
        shapes(&mut g, count, &mut s);
    }
    if run("nearest") {
        searches(&mut g, count, &mut n);
    }
    println!(
        "{{\"per_entry\":{count},\"draw\":[{},{}],\"shapes\":[{},{}],\"nearest\":[{},{}]}}",
        d.same, d.refused, s.same, s.refused, n.same, n.refused
    );
}
