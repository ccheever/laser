extern crate self as exact_apple_images;
#[path = "adapter/lib.rs"]
mod k;
include!(env!("BENCH"));
#[derive(Default, Debug, PartialEq)]
struct Capture {
    calls: usize,
    args: [u64; 6],
    reply: bool,
}
pub struct Target(u64);

// Observe the companion boundary without constructing an image session.
#[inline(never)]
pub unsafe fn scroll(
    raw: *mut std::ffi::c_void,
    session: u64,
    target: *const Target,
    x: f64,
    m: f64,
    end: bool,
) -> bool {
    let dst = &mut *raw.cast::<Capture>();
    dst.calls += 1;
    dst.args = [
        raw as u64,
        session,
        (*target).0,
        x.to_bits(),
        m.to_bits(),
        end as u64,
    ];
    dst.reply
}
#[path = "reference.rs"]
mod reference;
fn sample(use_k: bool, i: u64) -> ([u64; 6], bool) {
    let mut c = Capture {
        reply: i & 2 != 0,
        ..Default::default()
    };
    let ptr = std::ptr::addr_of_mut!(c).cast();
    let t = Target(37);
    let call = if use_k {
        k::exact_images_scrolled
    } else {
        reference::exact_images_scrolled
    };
    let x = match i {
        0 => -0.0,
        1 => f64::INFINITY,
        2 => f64::from_bits(0x7ff8000000000042),
        6 => f64::NEG_INFINITY,
        _ => f64::from_bits(i),
    };
    let m = if i < 6 { -17.5 } else { match i {
        6 => -0.0,
        7 => f64::NEG_INFINITY,
        8 => f64::from_bits(0x7ff8000000000033),
        9 => f64::INFINITY,
        10 => f64::from_bits(1),
        _ => f64::from_bits(i.rotate_left(27)),
    }};
    let ok = unsafe { call(ptr, !i, &t, x, m, i & 1 != 0) };
    assert_eq!(c.calls, 1);
    assert_eq!(c.args[0], ptr as u64);
    c.args[0] = 19;
    (c.args, ok)
}
fn main() {
    let mode = std::env::args().nth(1);
    if mode.is_none() {
        for i in 0..6 {
            let ([a, b, c, d, e, f], ret) = sample(false, i);
            println!("pub fn test_ir_{i}() -> bool:\n  return ir_case(raw:{a},session:{b},target:{c},offset:{d},maximum:{e},completed:{},reply:{},expected:{ret})",f!=0,i&2!=0);
        }
    } else if mode.as_deref() == Some("compare") {
        let skip = std::env::var_os("SKIP_K").is_some();
        let mut n = 0;
        for i in (0..11).chain((0u64..10000).map(|x| x.wrapping_mul(11400714819323198485))) {
            assert_eq!(
                sample(false, i),
                if skip {
                    ([0; 6], false)
                } else {
                    r9_answer(sample(true, i), || sample(false,i))
                }
            );
            n += 1;
        }
        println!("matched {n} calls");
    } else {
        bench(100000, |k, i| {
            std::hint::black_box(sample(k, i as u64));
        });
    }
}
