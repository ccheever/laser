// Compile both original bodies and installed bridge in this driver. rustc
// selects arithmetic overflow independently of debug assertions in each run.
pub use contract_syntax::*;
include!(env!("CS_MODULES"));
use members_ffi as k;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn main() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut overflow = 0;
    for name in ["trim", "length", "other"] {
        for index in [
            0,
            1,
            u32::MAX as usize,
            1usize << 32,
            usize::MAX - 1,
            usize::MAX,
        ] {
            let a = catch_unwind(|| original::argument(name, index)).ok();
            let b = catch_unwind(|| ported::argument(name, index)).ok();
            assert_eq!(a, b, "argument({name}, {index})");
            assert_eq!(
                a.is_none(),
                cfg!(cs_checked) && name == "other" && index == usize::MAX
            );
            overflow += 1;
        }
    }
    let mut cuts = 0;
    for index in 0..8 {
        for bad in [1, usize::MAX] {
            let mut a = Component::default();
            let mut b = a.clone();
            let mut block = Component::default();
            let span = Span::default();
            block.states.push(Binding {
                name: "state".into(),
                expr: Expr::None(span),
                span,
            });
            block.persist.push(Persist {
                name: "stored".into(),
                span,
            });
            block.derives.push(Binding {
                name: "derived".into(),
                expr: Expr::None(span),
                span,
            });
            let mut c = [0; 8];
            c[index] = bad;
            macro_rules! cut {
                ($m:ident) => {
                    $m::Splice {
                        states: c[0],
                        persist: c[1],
                        derives: c[2],
                        resources: c[3],
                        mutations: c[4],
                        actions: c[5],
                        tasks: c[6],
                        sequences: c[7],
                    }
                };
            }
            let ra = catch_unwind(AssertUnwindSafe(|| {
                original_members::splice(&mut a, cut!(original_members), block.clone())
            }));
            let rb = catch_unwind(AssertUnwindSafe(|| {
                bridge::splice(&mut b, cut!(members), block)
            }));
            assert!(ra.is_err() && rb.is_err());
            assert_eq!(a, b, "state after bad cut at {index}");
            cuts += 1;
        }
    }
    std::panic::set_hook(hook);
    let mut limits = 0;
    for stride in [1u32, 2, 3, 4, 5, 6, 8] {
        let room = (u32::MAX as u64 - 1) / u64::from(stride);
        for total in [
            room - 1,
            room,
            room + 1,
            (1 << 32) - 1,
            1 << 32,
            (1 << 32) + 1,
        ] {
            let mut pos = 0;
            while pos < total {
                let size = k::cs_mem_window(total, pos, stride).unwrap();
                assert_eq!(u64::from(size), room.min(total - pos));
                pos += u64::from(size);
            }
            assert_eq!(pos, total);
            assert_eq!(k::cs_mem_window(total, pos, stride).unwrap(), 0);
            limits += 1;
        }
    }
    println!(
        "{overflow} argument checks, {cuts} caught splice states, {limits} logical loan boundaries"
    );
}
