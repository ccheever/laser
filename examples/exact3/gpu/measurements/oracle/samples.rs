#[path = "measurements/frame_blocks.rs"]
mod blocks;
#[path = "measurements/canvas.rs"]
mod canvas;
#[path = "measurements/painter/manifest.rs"]
mod painter;
#[path = "measurements/pipelines.rs"]
mod pipelines;
#[path = "measurements/quads/manifest.rs"]
mod quads;
#[path = "measurements/quad_recording.rs"]
mod recording;
mod ffi {
    pub fn thread_cpu_ns() -> u64 {
        0
    }
}
use exact_gpu_device::*;
use exact_gpu_manifest::*;
fn lit(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        s += &format!("\\x{b:02x}");
    }
    s + "\""
}
fn check(name: &str, call: &str, bytes: &[u8]) {
    println!("pub fn test_{name}() -> bool:");
    println!("\tvar d: FixedArray[u8, {}]=fixed_new()", bytes.len());
    println!("\tlet n={call}edit d: d.as_mut_slice())");
    println!("\treturn n==d.len and d.as_slice().eq_at(0,{})", lit(bytes));
}
fn main() {
    for (k, (i, w, h)) in [
        (0, 0, 0),
        (1, 256, 256),
        (12345, 42, 7),
        (u32::MAX, 1, u32::MAX),
    ]
    .into_iter()
    .enumerate()
    {
        check(
            &format!("canvas_{k}"),
            &format!("gm_canvas(i: {i}, w: {w}, h: {h}, "),
            &encode(&canvas::canvas(i, w, h)),
        );
        check(
            &format!("read_{k}"),
            &format!("gm_read(i: {i}, "),
            &encode(&canvas::read(i)),
        );
    }
    check("quad", "gm_quad_frame(", &encode(&recording::quad_frame()));
    for (i, n) in [
        0,
        87,
        9876543210,
        u32::MAX as u64 - 8,
        u64::MAX,
        0x793a93b9c71f4a22,
    ]
    .into_iter()
    .enumerate()
    {
        check(
            &format!("pipeline_{i}"),
            &format!("gm_pipelines(nonce: {n}, "),
            &encode(&pipelines::pipelines(n)),
        );
    }
    for paint in [true, false] {
        for (i, (compiler, libraries)) in [
            ("", vec![]),
            ("metal 3.1", vec![vec![1, 255], vec![0, 9, 12]]),
            ("a\0β", vec![vec![], vec![128], vec![0; 64]]),
        ]
        .into_iter()
        .enumerate()
        {
            let digest = std::array::from_fn(|k| (k + i) as u8);
            let f = if paint {
                painter::variant
            } else {
                quads::variant
            };
            let bytes = dump_entry(&f(libraries.clone(), compiler.into(), digest));
            println!("pub fn test_variant_{paint}_{i}() -> bool:");
            println!("\tvar d: FixedArray[u8, {}]=fixed_new()", bytes.len());
            println!("\tvar ends: FixedArray[u32, 3]=fixed_new()");
            let mut n = 0;
            for (k, lib) in libraries.iter().enumerate() {
                n += lib.len();
                println!("\tends[{k}]={n}");
            }
            println!(
                "\tlet n=gm_variant(painter: {paint}, compiler: {}, digest: {}, libraries: {}, ends: ends.as_slice().take({}), edit dst: d.as_mut_slice())",
                lit(compiler.as_bytes()),
                lit(&digest),
                lit(&libraries.concat()),
                libraries.len()
            );
            println!(
                "\treturn n==d.len and d.as_slice().eq_at(0,{})",
                lit(&bytes)
            );
        }
    }
    for (i, v) in [
        vec![1.],
        vec![-0., 0.],
        vec![4., -2., 7., 1.],
        vec![1., 2., 3., 4., 5.],
        vec![f64::NEG_INFINITY, 2., 5., f64::INFINITY],
        vec![f64::from_bits(0xfff8000000000001), -0., 3., 4., f64::NAN],
    ]
    .into_iter()
    .enumerate()
    {
        let result = blocks::spread(v.iter().copied());
        println!("pub fn test_spread_{i}() -> bool:");
        println!("\tvar v: FixedArray[u64, {}]=fixed_new()", v.len());
        for (k, x) in v.iter().enumerate() {
            println!("\tv[{k}]={}", x.to_bits());
        }
        println!("\tvar r: FixedArray[u64, 3]=fixed_new()");
        println!(
            "\tif not gm_spread(edit v: v.as_mut_slice(), edit result: r.as_mut_slice()): return false"
        );
        println!(
            "\treturn r[0]=={} and r[1]=={} and r[2]=={}",
            result[0].to_bits(),
            result[1].to_bits(),
            result[2].to_bits()
        );
    }
}
