// The equivalent Rust section is the previous host projection. Shipping
// Rust works directly on the parsed tree and has no standalone projection.
use std::hint::black_box;
use std::time::Instant;

fn project(fields: &[u32], native: bool) -> Definitions {
    let mut result = Definitions::default();
    if native {
        result.append(4, 128, fields).unwrap();
    } else {
        for r in fields.chunks_exact(8) {
            let (defs, xy) = match r[6] {
                4 => (&mut result.tokens, &mut result.aliases),
                3 => (&mut result.dials, &mut result.decls),
                _ => continue,
            };
            defs.extend([4, 128 + r[0], r[1], 128 + r[2], r[3], r[7]]);
            xy.extend_from_slice(&r[4..6]);
        }
    }
    result
}
fn reserved(r: &Definitions) -> usize {
    4 * (r.tokens.capacity() + r.aliases.capacity() + r.dials.capacity() + r.decls.capacity())
}
fn definition_bench() {
    let mut rows = Vec::new();
    for i in 0..256 {
        rows.extend([
            8 * i,
            2,
            8 * i + 4,
            3,
            i + 1,
            5,
            [4, 6, 4, 3][i as usize % 4],
            i % 2,
        ]);
    }
    let a = project(&rows, false);
    let b = project(&rows, true);
    assert_eq!(
        (&a.tokens, &a.aliases, &a.dials, &a.decls),
        (&b.tokens, &b.aliases, &b.dials, &b.decls)
    );
    println!(
        "pair,first,rows,calls,rust_ns,adapted_ns,duplicate_ns,rust_reserved,adapted_reserved"
    );
    for pair in 0..18 {
        let mut times = [0; 3];
        for j in 0..3 {
            let k = (pair + j) % 3;
            let begin = Instant::now();
            for _ in 0..256 {
                black_box(project(black_box(&rows), k == 1));
            }
            times[k] = begin.elapsed().as_nanos();
        }
        println!(
            "{pair},{},256,256,{},{},{},{},{}",
            pair % 3,
            times[0],
            times[1],
            times[2],
            reserved(&a),
            reserved(&b)
        );
    }
}
