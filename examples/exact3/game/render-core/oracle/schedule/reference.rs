// Every public value comes from the unmodified release crate. suite_example
// is extracted verbatim from tests/suite.rs at build time.
use exact_game_render_core::{PassCamera, PassTarget, Role, ScheduledPass};
include!("suite_example.rs");

fn record(args: &[u32], pass: ScheduledPass) {
    let color = pass.clear_color.unwrap_or_default().map(f32::to_bits);
    let name = match pass.name {
        "color" => 1,
        "depth" => 2,
        other => panic!("unexpected pass {other}"),
    };
    let role = match pass.role {
        Role::Color => 0,
        Role::DepthOnly => 1,
        _ => unreachable!(),
    };
    assert!(matches!(pass.camera, PassCamera::View));
    assert!(matches!(pass.target, PassTarget::View));
    let n = pass.reads.len() as u32;
    let reads = if n == 0 { 0 } else { 3 };
    let fields = [
        name,
        role,
        0,
        0,
        0,
        0,
        0,
        0,
        pass.clear_color.is_some() as u32,
        color[0],
        color[1],
        color[2],
        color[3],
        pass.clear_depth as u32,
        0,
        reads,
        n,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        pass.encoded_only as u32,
        pass.tile.is_some() as u32,
        0,
        0,
        0,
        0,
        pass.clear_only as u32,
    ];
    println!(
        "{}",
        args.iter()
            .chain(fields.iter())
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}

fn main() {
    record(&[0; 10], ScheduledPass::color());
    record(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0], ScheduledPass::depth_only());
    let example = suite_example();
    assert_eq!(example.reads, &["shade"]);
    record(&[0, 1, 0, 0, 0, 0, 0, 0, 3, 1], example);
    static READS: [&str; 5] = ["shade", "a", "b", "c", "d"];
    let mut seed = 0x45ad3107_u32;
    for i in 0..24 {
        let depth = i % 2 == 1;
        let clear = i & 2 != 0;
        let present = i & 4 != 0;
        let mut bits = [0; 4];
        if present {
            for v in &mut bits {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *v = seed;
            }
        }
        let n = i % 6;
        let at = if n == 0 { 0 } else { 3 };
        let p = if depth {
            ScheduledPass::depth_only()
        } else {
            ScheduledPass::color()
        };
        let p = p
            .clear(present.then(|| bits.map(f32::from_bits)), clear)
            .reads(&READS[..n]);
        record(
            &[
                depth as u32,
                1,
                present as u32,
                clear as u32,
                bits[0],
                bits[1],
                bits[2],
                bits[3],
                at,
                n as u32,
            ],
            p,
        );
    }
}
