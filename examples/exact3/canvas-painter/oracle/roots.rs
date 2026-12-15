// Compare signed zero directly. Interpolation would hide its sign.
include!(concat!(env!("S"), "/reference/canvas-painter/src/gradient.rs"));
#[link(name = "engine", kind = "static")]
unsafe extern "C" {}
#[allow(dead_code)]
mod k {
    include!(concat!(env!("S"), "/abi/engine.rs"));
}

fn main() {
    let m = Matrix::new(1., 0., 0., 1., -0.5, -0.5);
    let mut count = 0;
    for (from, to) in [
        ([0., 0., 1e-200], [0., 0., 1e150]),
        ([1e-200, 0., 0.], [1e150, 0., 2e150]),
        ([1e-200, 0., 0.], [2e150, 0., 1e150]),
    ] {
        let v = Kind::Radial { from, to }.offset(m, 0, 0).unwrap();
        let mut q = [0; 15];
        q[0] = 31;
        q[1..4].copy_from_slice(&from.map(f64::to_bits));
        q[4..7].copy_from_slice(&to.map(f64::to_bits));
        q[7..13].copy_from_slice(&m.operands().map(f64::to_bits));
        let bits = k::cp_offset(&q, 0, 0).unwrap();
        println!("{:016x} {bits:016x}", v.to_bits());
        assert_eq!(bits, v.to_bits(), "{from:?} {to:?}");
        count += 1;
    }
    eprintln!("{count} radial comparisons");
}
