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
            _ => self.bits(),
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
fn main() {
    let mut g = Gen(58121077);
    let mut wire = vec![];
    let mut nodes = vec![];
    let mut slots = vec![];
    let mut yes = 0;
    let mut env = Env::new(0., 0., 0., 0.);
    let mut text = [0; 384];
    let xy = |x: f32, y: f32| x.to_bits() as u64 | ((y.to_bits() as u64) << 32);
    for i in 0..1_000_000 {
        wire.clear();
        g.expr(i % 5, &mut wire);
        let n = q::scan(&wire).1.unwrap();
        env.viewport_width = f32::from_bits(g.number() as u32);
        env.viewport_height = f32::from_bits(g.number() as u32);
        env.root_font_size = f32::from_bits(g.number() as u32);
        env.screen = (i % 3 == 1).then_some((223., 198.));
        let basis = (i % 4 != 1).then(|| f64::from_bits(g.number()));
        let ctx = [
            u64::from(basis.is_some()) + 2 * u64::from(env.screen.is_some()),
            basis.unwrap_or_default().to_bits(),
            xy(env.viewport_width, env.viewport_height),
            xy(223., 198.),
            env.root_font_size.to_bits() as u64,
        ];
        nodes.resize(2 * wire.len(), 0);
        let count = (k::ks_calc_read(&wire, &mut nodes).unwrap() >> 32) as usize;
        slots.resize(count, 0);
        let actual = k::ks_calc_value(&nodes[..count * 2], &ctx, &mut slots)
            .unwrap()
            .then(|| f64::from_bits(slots[0]));
        let expected = n.value(&env, basis);
        if !(actual.is_some_and(f64::is_nan) && expected.is_some_and(f64::is_nan)) {
            assert_eq!(
                actual.map(f64::to_bits),
                expected.map(f64::to_bits),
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
    println!("1000000 expressions {yes} defined plus narrowing and literals");
}
