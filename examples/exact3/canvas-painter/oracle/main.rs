use exact_canvas::list::{Op, Writer};
use exact_canvas_painter::canvas_list;
use exact_gpu_painter::{Ink, PainterCommand};
include!(concat!(env!("S"), "/abi/solid.rs"));

fn main() {
    let mut seed = 12345678u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as f64
    };
    let mut cases = vec![];
    for a in [0, 1, 70, 128, 254, 255] {
        cases.push(([37., 218., 12., 1.], a as f64 / 255., 0));
    }
    cases.extend([
        ([195., 0., 0., 1.], 0.625 * 7. / 16., 0),
        ([255.; 4].map(|_| 1.), 1., 0),
    ]);
    for op in 0..26 {
        cases.push((
            [random(), random(), random(), random() / 255.],
            random() / 255.,
            op,
        ));
    }
    for (rgba, alpha, op) in cases {
        let mut w = Writer::new();
        w.op(Op::FillColor, &rgba);
        w.op(Op::GlobalAlpha, &[alpha]);
        w.op(Op::Composite, &[op as f64]);
        w.op(Op::FillRect, &[0., 0., 4., 4.]);
        let list = canvas_list(&[&w.finish()], [4, 4]).unwrap();
        let PainterCommand::Draw { ink, op, .. } = &list.0[1] else {
            panic!()
        };
        let (mode, channels) = match ink {
            Ink::Solid(c) => (0, c.map(f32::to_bits)),
            Ink::Floored(c) => (1, c.map(u32::from)),
            _ => unreachable!(),
        };
        let [r, g, b, a] = rgba;
        let vals = [r / 255., g / 255., b / 255., a, alpha].map(|v| v as f32);
        let [r, g, b, a, f] = vals;
        let mut got = [0; 4];
        assert_eq!(cp_solid(r, g, b, a, f, *op as u32, &mut got).unwrap(), mode);
        assert_eq!(got, channels);
        for v in vals {
            print!("{} ", v.to_bits())
        }
        println!(
            "{} {} {} {} {} {}",
            *op as u32, mode, channels[0], channels[1], channels[2], channels[3]
        );
    }
}
