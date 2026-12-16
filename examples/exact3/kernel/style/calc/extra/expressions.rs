use exact_kernel_style::style::{
    calc::{self, ks_observe as q, Unit},
    Env,
};
use laser_style as k;
struct Gen(u64);
impl Gen {
    fn bits(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn number(&mut self) -> u64 {
        match self.bits() % 20 {
            0 => 0,
            1 => (-0f64).to_bits(),
            2 => f64::NAN.to_bits(),
            3 => f64::INFINITY.to_bits(),
            4 => f64::NEG_INFINITY.to_bits(),
            5 => 1,
            _ => self.bits(),
        }
    }
    fn single(&mut self) -> f32 {
        match self.bits() % 20 {
            0 => 0.,
            1 => -0.,
            2 => f32::NAN,
            3 => f32::INFINITY,
            4 => f32::NEG_INFINITY,
            5 => f32::from_bits(1),
            _ => f32::from_bits(self.bits() as u32),
        }
    }
    fn val(&mut self, tree: &mut Vec<u8>) {
        tree.push(0);
        tree.extend(self.number().to_le_bytes());
        let tag = (self.bits() % 20) as u8;
        tree.push(if tag == 19 { 128 } else { tag });
    }
    fn expr(&mut self, depth: usize, tree: &mut Vec<u8>) {
        if depth == 0 {
            self.val(tree);
            return;
        }
        let tag = (2 + self.bits() % 7) as u8;
        tree.push(tag);
        match tag {
            8 => {
                for j in 0..3 {
                    let present = j == 1 || self.bits() & 1 == 0;
                    tree.push(u8::from(present));
                    if present {
                        self.expr(depth - 1, tree)
                    }
                }
            }
            4 | 5 => self.expr(depth - 1, tree),
            _ => {
                let len = (self.bits() % 4 + 1) as u8;
                tree.push(len);
                for _ in 0..len {
                    self.expr(depth - 1, tree)
                }
            }
        }
    }
}
// NaN payload and sign can differ by architecture. Keep both zeros distinct.
fn comparable(x: f64) -> u64 {
    if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    }
}

fn tie_rules() {
    // Probe the platform operation on variable inputs and check both
    // viewport and container units through the production evaluator.
    for x in std::hint::black_box([0f32, -0.]) {
        for y in std::hint::black_box([0f32, -0.]) {
            for (unit, expected) in [(5, x.min(y)), (6, x.max(y)), (17, x.min(y)), (18, x.max(y))] {
                let tree = [unit * 256, 1f64.to_bits()];
                let ctx = [
                    4 * u64::from(cfg!(target_arch = "aarch64")),
                    0,
                    u64::from(x.to_bits()) | (u64::from(y.to_bits()) << 32),
                    0,
                    0,
                ];
                let mut out = [0];
                assert!(k::ks_calc_execute(&tree, &ctx, &[], &mut [0; 2], &mut out).unwrap());
                assert_eq!(
                    out[0],
                    f64::from(expected).to_bits(),
                    "{x:?}, {y:?}, unit {unit}"
                );
            }
        }
    }
}
fn main() {
    tie_rules();
    let mut g = Gen(58121077);
    let mut wire = vec![];
    let mut nodes = vec![];
    let mut slots = vec![];
    let mut yes = 0;
    let mut env = Env::new(0., 0., 0., 0.);
    let mut text = [0; 384];
    let xy = |x: f32, y: f32| x.to_bits() as u64 | ((y.to_bits() as u64) << 32);
    let trials = 1_000_000;
    dimensions(trials);
    for i in 0..trials {
        wire.clear();
        g.expr(i % 5, &mut wire);
        let n = q::scan(&wire).1.unwrap();
        env.viewport_width = g.single();
        env.viewport_height = g.single();
        env.root_font_size = g.single();
        let screen = (g.single(), g.single());
        env.screen = (i % 3 == 1).then_some(screen);
        let basis = (i % 4 != 1).then(|| f64::from_bits(g.number()));
        let ctx = [
            u64::from(basis.is_some())
                + 2 * u64::from(env.screen.is_some())
                + 4 * u64::from(cfg!(target_arch = "aarch64")),
            basis.unwrap_or_default().to_bits(),
            xy(env.viewport_width, env.viewport_height),
            xy(screen.0, screen.1),
            env.root_font_size.to_bits() as u64,
        ];
        nodes.resize(2 * wire.len(), 0);
        let count = (k::ks_calc_read(&wire, &mut nodes).unwrap() >> 32) as usize;
        slots.resize(count, 0);
        let actual = k::ks_calc_execute(
            &nodes[..count * 2],
            &ctx,
            &[],
            &mut vec![0; count * 2],
            &mut slots,
        )
        .unwrap()
        .then(|| f64::from_bits(slots[0]));
        let expected = n.value(&env, basis);
        {
            assert_eq!(
                actual.map(comparable),
                expected.map(comparable),
                "value {i} {n:?} {ctx:?}"
            );
        }
        yes += usize::from(actual.is_some());
        let x = f64::from_bits(g.number());
        assert_eq!(
            k::ks_style_calc_narrow(x.to_bits()).unwrap(),
            calc::narrow(x).to_bits(),
            "narrow {i} {:x}",
            x.to_bits()
        );
        let len = k::ks_calc_literal(x.to_bits(), b"rem", &mut text).unwrap() as usize;
        assert_eq!(
            &text[..len],
            q::literal(x, Unit::Rem).as_bytes(),
            "literal {i} {:x}",
            x.to_bits()
        );
    }
    println!("{trials} expressions {yes} defined plus narrowing and literals");
}

fn dimensions(trials: usize) {
    use exact_kernel_style::style::{Dimension, Edge, Rect, Region, SegmentVar, ViewportUnit};
    exact_kernel_style::link_segments();
    let mut g = Gen(0x4398ac);
    for i in 0..trials {
        let a = g.single();
        let b = g.single();
        let basis = (i % 3 != 0).then(|| f64::from_bits(g.number()));
        let mut env = Env::new(g.single(), g.single(), g.single(), g.single());
        env.viewport_width = g.single();
        env.viewport_height = g.single();
        env.cols = 2;
        let r = Rect {
            x: g.single(),
            y: g.single(),
            width: g.single(),
            height: g.single(),
        };
        env.segments = vec![r, r];
        let mut fields = [0; 44];
        fields[..6].copy_from_slice(&[
            env.top.to_bits(),
            env.right.to_bits(),
            env.bottom.to_bits(),
            env.left.to_bits(),
            2,
            1,
        ]);
        for item in fields[36..].chunks_exact_mut(4) {
            item.copy_from_slice(&[
                r.x.to_bits(),
                r.y.to_bits(),
                r.width.to_bits(),
                r.height.to_bits(),
            ]);
        }
        let ctx = [
            8 + u64::from(basis.is_some()) + 4 * u64::from(cfg!(target_arch = "aarch64")),
            basis.unwrap_or_default().to_bits(),
            u64::from(env.viewport_width.to_bits())
                | (u64::from(env.viewport_height.to_bits()) << 32),
            0,
            0,
        ];
        let mut d = k::KsDimension {
            tag: (i % 8) as u32 + 1,
            aBits: a.to_bits(),
            bBits: b.to_bits(),
            ..Default::default()
        };
        let e = Edge::ALL[(i / 8) % 4];
        d.edge = e as u32;
        let input = match d.tag {
            2 => Dimension::Points(a),
            3 => Dimension::Percent(a),
            4 => Dimension::Calc(a, b),
            5 => Dimension::Env(e, a),
            6 => {
                d.kind = ((i / 8) % 5) as u32;
                Dimension::Region(Region::ALL[d.kind as usize], e, a)
            }
            7 => {
                d.kind = ((i / 8) % 6) as u32;
                d.x = ((i / 48) % 3) as u32;
                Dimension::Segment(SegmentVar::ALL[d.kind as usize], d.x as u8, 0, a)
            }
            8 => {
                d.kind = ((i / 8) % 10) as u32;
                Dimension::Viewport(ViewportUnit::ALL[d.kind as usize], a)
            }
            _ => {
                d.tag = 0;
                Dimension::Auto
            }
        };
        let mut bits = [0];
        let status = k::ks_calc_sub_dimension(&d, &[], &ctx, &fields, &mut [], &mut bits).unwrap();
        assert!(status <= 1);
        let expected = q::sub(input.clone(), &env, basis).map(comparable);
        assert_eq!(
            (status == 1).then(|| comparable(f64::from_bits(bits[0]))),
            expected,
            "dimension {i}, {input:?} {ctx:?}, a={:x} b={:x}",
            a.to_bits(),
            b.to_bits()
        );
    }
}
