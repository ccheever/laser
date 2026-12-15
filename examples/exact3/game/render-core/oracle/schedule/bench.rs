use exact_game_render_core::ScheduledPass;
use std::hint::black_box;
use std::time::Instant;

mod k {
    include!("abi/rc.rs");
}

static READS: &[&str] = &["shade"];
const N: u32 = 250_000;

#[inline(never)]
fn rust_record(is_depth: bool, d: bool, bits: u32) -> k::RcScheduledPass {
    k::RcScheduledPass {
        name: if is_depth { 2 } else { 1 },
        role: is_depth as u32,
        has_color: 1,
        red: bits,
        green: bits,
        blue: bits,
        alpha: bits,
        clear_depth: d as u8,
        reads: 3,
        read_count: 1,
        ..Default::default()
    }
}

fn build(which: u32) -> u64 {
    let mut sum = 0;
    for i in 0..N {
        let z = black_box(i);
        let depth = z & 1 == 1;
        let clear = z & 2 != 0;
        let bits = 0x3f000000 + z;
        let (role, red, count, d) = if which == 0 || which == 3 {
            let p = if depth {
                ScheduledPass::depth_only()
            } else {
                ScheduledPass::color()
            };
            let p = black_box(p.clear(Some([f32::from_bits(bits); 4]), clear).reads(READS));
            (
                p.role as u32,
                p.clear_color.unwrap()[0].to_bits(),
                p.reads.len() as u32,
                p.clear_depth,
            )
        } else {
            let p = if which == 1 {
                rust_record(depth, clear, bits)
            } else {
                let mut p = if depth {
                    k::rc_scheduled_pass_depth_only()
                } else {
                    k::rc_scheduled_pass_color()
                }
                .unwrap();
                assert!(
                    k::rc_scheduled_pass_clear(&mut p, 1, clear as u8, bits, bits, bits, bits)
                        .unwrap()
                );
                assert!(k::rc_scheduled_pass_reads(&mut p, 3, 1).unwrap());
                p
            };
            let p = black_box(p);
            (p.role, p.red, p.read_count, p.clear_depth != 0)
        };
        sum += u64::from(role + red + count + d as u32);
    }
    sum
}

fn main() {
    eprintln!(
        "rows={} rust={} K={} bytes",
        N,
        size_of::<ScheduledPass>(),
        size_of::<k::RcScheduledPass>()
    );
    println!("round,first,shipping_ns,equivalent_ns,k_ns,control_ns,checksum");
    let expected = build(0);
    for round in 0..24 {
        let mut ns = [0; 4];
        for j in 0..4 {
            let which = (round + j) % 4;
            let start = Instant::now();
            let value = build(black_box(which));
            ns[which as usize] = start.elapsed().as_nanos();
            assert_eq!(value, expected);
        }
        if round >= 3 {
            println!(
                "{},{},{},{},{},{},{}",
                round - 3,
                round % 4,
                ns[0],
                ns[1],
                ns[2],
                ns[3],
                expected
            );
        }
    }
}
