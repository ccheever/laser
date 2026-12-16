include!("reference.rs");
include!("inputs.rs");

fn vector(name: &str, input: &[u8], output: &[u8]) {
    let hex = |data: &[u8]| data.iter().map(|b| format!("{b:02x}")).collect::<String>();
    println!("{name}:{}:{}", hex(input), hex(output));
}

fn commands(raw: &[u8]) -> Result<Vec<String>, String> {
    let result = recorded_canvas::commands(raw);
    let mut bytes = Vec::new();
    match &result {
        Ok(lines) => {
            bytes.push(b'+');
            for line in lines {
                bytes.extend(line.as_bytes());
                bytes.push(0);
            }
        }
        Err(message) => {
            bytes.push(b'!');
            bytes.extend(message.as_bytes());
        }
    }
    vector("commands", raw, &bytes);
    result
}

fn main() {
    use exact_canvas::list::{Op, Writer};
    vector("header", &[], build::header().as_bytes());
    recorded_commands_admit_the_map_subset_and_name_unsupported_operations();
    the_recorded_replay_names_each_other_opcode();
    fixture_recordings().unwrap();
    for raw in [b"".as_slice(), b"EC2D\x01\0\0\0", b"notvalid", b"EC2D\x02\0\0\0",
                b"EC2D\x01\0\0\0a", b"EC2D\x01\0\0\0abcdefgh",
                b"EC2D\x01\0\0\0\x01\0\0\0\0\0\0\0a",
                b"EC2D\x01\0\0\0\x04\0\0\0\xff\xff\xff\xff",
                b"EC2D\x01\0\0\0\x3d\0\0\0\xff\xff\xff\xff"] {
        let _ = commands(raw);
    }
    let mut one = |op, args: &[f64]| {
        let mut writer = Writer::new();
        writer.op(op, args);
        let _ = commands(&writer.finish());
    };
    for value in [0., -0., -1., 1., 2., f64::NAN, f64::INFINITY, f64::from_bits(1),
                  0.0001, 1e-5, 1e16, f64::MAX, 1.25] {
        one(Op::LineWidth, &[value]);
        one(Op::Fill, &[value]);
    }
    one(Op::FillColor, &[0., 127.5, 255., 0.25]);
    one(Op::StrokeColor, &[255., 1., 127.5, 1.]);
    one(Op::StrokeColor, &[0., 0., 0., 1.01]);
    one(Op::SetTransform, &[1., 2., 3., 4., 5., 6.]);
    one(Op::SetTransform, &[1., 0., 0., f64::from_bits(1), 1., 2.]);
    one(Op::SetTransform, &[f64::MAX, 0., 0., 2., 1., 2.]);
    one(Op::LineDash, &[0.; 6]);
    one(Op::LineDash, &[0.; 7]);
    one(Op::MoveTo, &[-0., 1.]);
    let mut seed = 4417u64;
    for op in [Op::MoveTo, Op::LineTo, Op::QuadTo, Op::CubicTo, Op::FillRect,
               Op::StrokeRect, Op::ClearRect] {
        let values = (0..op.arity().unwrap()).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed as i64 as f64) / 1e17
        }).collect::<Vec<_>>();
        one(op, &values);
    }
}
