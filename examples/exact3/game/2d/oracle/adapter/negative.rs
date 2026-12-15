#![allow(dead_code)]
#[path = "observed.rs"]
mod g2;
#[path = "reference_sort.rs"]
mod reference;
enum Blend {
    Opaque,
    Alpha,
    Add,
}
enum Order {
    Y,
    Key(i32),
}
#[derive(Clone, Copy)]
struct Vec2 {
    x: f32,
    y: f32,
}
#[derive(Clone, Copy)]
struct Size {
    width: f32,
    height: f32,
}
#[derive(Clone, Copy)]
struct Insets {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}
impl Vec2 {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    fn packed(self) -> u64 {
        u64::from(self.x.to_bits()) | (u64::from(self.y.to_bits()) << 32)
    }
}
const PLACEMENT: u64 = 0x42940000_c15c0000;
const KEY: u64 = 0x47ab_cdef_0123_4567;
thread_local! { static INJECT:std::cell::Cell<bool>=const{std::cell::Cell::new(false)}; }
mod refusal {
    pub fn order_y(_: f32) -> ! {
        panic!("invalid y")
    }
}

thread_local! { static CALLS:std::cell::RefCell<Vec<(&'static str,Vec<u32>)>>=Default::default(); }
fn record(name: &'static str, args: &[u32]) {
    CALLS.with(|c| c.borrow_mut().push((name, args.to_vec())))
}
fn watch<T>(name: &str, args: &[u32], f: impl FnOnce() -> T) -> (Option<T>, bool) {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok();
    let calls = CALLS.take();
    (
        result,
        calls.len() == 1 && calls[0].0 == name && calls[0].1 == args,
    )
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut totals = [0; 9];
    for row in include_str!("vectors.txt")
        .lines()
        .filter_map(|s| s.strip_prefix("sort "))
    {
        let v: Vec<u32> = row.split_whitespace().map(|s| s.parse().unwrap()).collect();
        let key = u64::from(v[5]) | (u64::from(v[6]) << 32);
        let y = f32::from_bits(v[4]);
        let expected = std::panic::catch_unwind(|| reference::rekey_y(key, y)).ok();
        for (i, call) in [live::rekey_y, removed::rekey_y, partial::rekey_y]
            .into_iter()
            .enumerate()
        {
            let (result, seen) = watch("g2_rekey_y", &[v[5], v[6], v[4]], || call(key, y));
            assert_eq!(result, expected);
            match i {
                0 => {
                    assert!(seen, "missing rekey_y at {key:x}, {:x}", v[4]);
                    totals[0] += 1;
                }
                1 => {
                    assert!(!seen);
                    totals[2] += 1;
                }
                _ => {
                    assert_eq!(seen, !(y >= 0.0));
                    totals[3] += u32::from(!seen);
                }
            }
        }
    }
    assert!(totals[3] < totals[0]);
    for i in 0..4 {
        for x in [-1.0, -0.0, 0.0, 1.0, f32::INFINITY, f32::NAN] {
            let mut v = [2.0; 4];
            v[i] = x;
            let p = Vec2 { x: v[0], y: v[1] };
            let s = Vec2 { x: v[2], y: v[3] };
            let args = v.map(f32::to_bits);
            let rect = std::panic::catch_unwind(|| Rust::validate_rect("rect", p, s)).ok();
            let clip = std::panic::catch_unwind(|| Rust::validate_clip(Some(v))).ok();
            for call in [Live::validate_rect, Fallback::validate_rect] {
                assert_eq!(
                    watch("g2_hud_rect", &args, || call("rect", p, s)),
                    (rect, true)
                );
            }
            assert_eq!(
                watch("g2_hud_rect", &args, || Live::validate_clip(Some(v))),
                (clip, true)
            );
            assert_eq!(
                watch("g2_hud_rect", &args, || Fallback::validate_clip(Some(v))),
                (clip, false)
            );
            totals[1] += 2;
            totals[4] += 1;
        }
    }
    for (tag, anchor) in anchor::ALL.into_iter().enumerate() {
        for (width, left, length) in [(3.0, 1e-8, 3.0), (130.0, 3.25, 20.0), (4.0, 12.0, 1.0)] {
            let view = Size {
                width,
                height: 85.0,
            };
            let safe = Insets {
                left,
                right: 0.0,
                top: 4.0,
                bottom: 1.0,
            };
            let size = Vec2::new(length, 15.0);
            let offset = Vec2::new(0.0, -2.0);
            let args = [
                tag as u32,
                width.to_bits(),
                view.height.to_bits(),
                left.to_bits(),
                safe.top.to_bits(),
                0,
                safe.bottom.to_bits(),
                length.to_bits(),
                size.y.to_bits(),
                0,
                offset.y.to_bits(),
            ];
            let expected = control::ALL[tag].place(view, safe, size, offset).packed();
            assert_ne!(expected, PLACEMENT);
            for inject in [false, true] {
                INJECT.set(inject);
                let answer = if inject { PLACEMENT } else { expected };
                let positive = watch("g2_anchor", &args, || {
                    anchor.place(view, safe, size, offset).packed()
                });
                if positive != (Some(answer), true) {
                    eprintln!("HudAnchor::place did not propagate g2_anchor for tag {tag}, injected={inject}");
                    std::process::exit(1);
                }
                let discarded = watch("g2_anchor", &args, || {
                    discard::ALL[tag].place(view, safe, size, offset).packed()
                });
                assert_eq!(discarded, (Some(expected), true));
                if inject {
                    assert_ne!(positive, discarded);
                    totals[6] += 1;
                }
                totals[5] += 1;
            }
        }
    }
    INJECT.set(true);
    for y in [-1.0f32, 0.0, 1.0] {
        assert_eq!(
            watch("g2_rekey_y", &[0, 0, y.to_bits()], || live::rekey_y(0, y)),
            (Some(KEY), true)
        );
        totals[7] += 1;
    }
    for size in [2.0f32, -2.0] {
        let args = [1.0, 1.0, size, size];
        let bits = args.map(f32::to_bits);
        let expected = if size < 0.0 { Some(()) } else { None };
        assert_eq!(
            watch("g2_hud_rect", &bits, || Live::validate_clip(Some(args))),
            (expected, true)
        );
        assert_eq!(
            watch("g2_hud_rect", &bits, || Live::validate_rect(
                "rect",
                Vec2::new(1.0, 1.0),
                Vec2::new(size, size)
            )),
            (expected, true)
        );
        totals[8] += 2;
    }
    INJECT.set(false);
    for n in totals {
        println!("{n}");
    }
}
