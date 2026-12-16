// Run unchanged in a private scratch copy of each projection. Each result
// contains every output bit or the full diagnostic of the rejecting call.
#[test]
fn aim_project_floats() {
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(std::env::var_os("AIM_BITS").unwrap()).unwrap(),
    );
    use std::io::Write;
    let edge = [
        0, 0x80000000, 1, 0x80000001, 0x7f800000, 0xff800000, 0x7fc00001, 0x7f800001, 0x7f7fffff,
        0xff7fffff,
    ];
    let mut seed = 0x38476f42u32;
    let n = std::env::var("AIM_ROWS").unwrap().parse::<usize>().unwrap();
    for i in 0..n {
        let mut input = [0u32; 4];
        if i < 4 * edge.len() {
            input[i % 4] = edge[i / 4];
        } else {
            for x in &mut input {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *x = seed;
            }
        }
        let [x, y, width, height] = input.map(f32::from_bits);
        let mut core = exact_core_scene::Tables::default();
        core.items.push(exact_core_scene::Item {
            node: exact_core_scene::Node {
                node: 1,
                x,
                y,
                width,
                height,
                ..Default::default()
            },
            children: Vec::new(),
        });
        match convert_tables(core, &[], &[], true) {
            Ok(tables) => {
                let a = tables.items[0].node;
                let bits = [a.x, a.y, a.width, a.height].map(f32::to_bits);
                assert_eq!(input, bits, "row {i}");
                writeln!(out, "{input:x?} {bits:x?}").unwrap()
            }
            Err(e) => writeln!(out, "{input:x?} {e}").unwrap(),
        }
    }
    out.flush().unwrap();
}
