// Compile the original module with debug seeds enabled.
include!("depth.rs");
#[path = "src/shader.rs"]
mod shader;
fn main() {
    use LayerDepthSeed::*;
    print!("placeholder_debug");
    for bytes in pending_particle().chunks_exact(4) {
        print!(" {}", u32::from_le_bytes(bytes.try_into().unwrap()));
    }
    println!();
    for (parts, op) in [
        (0u32, 0u32),
        (1, 0),
        (3, 0),
        (7, 0),
        (8, 0),
        (9, 0),
        (11, 0),
        (24, 0),
        (40, 0),
        (72, 0),
        (136, 0),
        (0, 1),
        (8, 2),
        (9, 3),
        (11, 4),
        (0, 5),
        (0, 6),
        (0, 7),
        (0, 8),
        (0, 9),
    ] {
        let mut a = shader::Parts::default();
        if parts & 8 != 0 {
            shader::shapes(
                &mut a,
                parts & 16 != 0,
                parts & 32 != 0,
                parts & 64 != 0,
                parts & 128 != 0,
            );
        }
        if parts & 1 != 0 {
            shader::numbers(&mut a, parts & 2 != 0, parts & 4 != 0);
        }
        let seed = match op {
            5 => Some(Omitted),
            6 => Some(Reversed),
            7 => Some(Unclamped),
            8 => Some(Fine),
            9 => Some(PastPlane),
            _ => None,
        };
        let calls = std::cell::Cell::new(0u32);
        let mark = |n: u32| calls.set((calls.get() << 8) | n);
        let text = shader::assemble(
            a,
            op == 4,
            seed,
            |s| {
                mark(10);
                match op {
                    1 => shader::patch_text(s),
                    2 | 3 => shader::patch_pixel(s, op == 3),
                    _ => s,
                }
            },
            |s| {
                mark(11);
                s
            },
        );
        assert_eq!(calls.get(), 0x0a0b);
        let h = text
            .bytes()
            .fold(0u64, |h, c| (h ^ u64::from(c)).wrapping_mul(0x100000001b3));
        println!(
            "shader {parts} {op} {} {} {}",
            text.len(),
            h as u32,
            h >> 32
        );
        std::fs::write(format!("shader-{parts}-{op}.wgsl"), text).unwrap();
    }
}
