//! @ref LLP 0046.033#revision — verify all rows before timing the real caller.
#![allow(dead_code, unused_imports, unexpected_cfgs)]
mod aligned;
mod compare;
mod early;
mod half;
mod integer;
mod lanecheck;
mod lanes;
mod pairs;
mod portable;
mod scratch;
mod stores;
mod vector;
include!("vectors.rs");
use std::hint::black_box;
type Bits = [u64; 4];
type Row = [Bits; 6];
type ResultPair = [Bits; 2];
type Arg = vector::LaserSlice<u64>;

fn reference([n, d, e, u, ..]: &Row) -> ResultPair {
    let a: Bits = std::array::from_fn(|i| e[i] | (n[i] & !d[i]));
    [a, std::array::from_fn(|i| a[i] | u[i])]
}

// Same slice/status/out convention. The shipping comparator still inlines.
#[unsafe(no_mangle)]
#[inline(never)]
unsafe extern "C" fn rust_transfer(
    n: Arg,
    d: Arg,
    e: Arg,
    u: Arg,
    out: *mut vector::Transfer,
) -> u32 {
    if n.len < 4 || d.len < 4 || e.len < 4 || u.len < 4 {
        return 1;
    }
    // Same initialized, aligned inputs and separate output as the K exports.
    let row = |s: Arg| unsafe { &*s.ptr.cast::<Bits>() };
    let [a, b, c, f] = [n, d, e, u].map(row);
    let [a0, a1, a2, a3]: Bits = std::array::from_fn(|i| c[i] | (a[i] & !b[i]));
    let [l0, l1, l2, l3] = [a0 | f[0], a1 | f[1], a2 | f[2], a3 | f[3]];
    unsafe {
        out.write(vector::Transfer {
            a0,
            a1,
            a2,
            a3,
            l0,
            l1,
            l2,
            l3,
        })
    }
    0
}

macro_rules! call {
    ($module:ident,$func:path,$row:expr) => {{
        let [n, d, e, u, ..] = $row;
        let view = |a: &Bits| $module::LaserSlice {
            ptr: a.as_ptr(),
            len: 4,
        };
        let mut out = std::mem::MaybeUninit::<$module::Transfer>::uninit();
        let f: unsafe extern "C" fn(_, _, _, _, *mut $module::Transfer) -> u32 = $func;
        let s = unsafe { black_box(f)(view(n), view(d), view(e), view(u), out.as_mut_ptr()) };
        assert_eq!(s, 0);
        let r = unsafe { out.assume_init() };
        [[r.a0, r.a1, r.a2, r.a3], [r.l0, r.l1, r.l2, r.l3]]
    }};
}

fn verify(row: &Row) {
    let expected = reference(row);
    assert_eq!(vectors(&row[0], &row[1], &row[2], &row[3]), expected);
    assert_eq!(call!(vector, rust_transfer, row), expected);
    assert_eq!(call!(vector, vector::ffi::vector_transfer, row), expected);
    assert_eq!(
        call!(aligned, aligned::ffi::aligned_transfer, row),
        expected
    );
    assert_eq!(
        call!(integer, integer::ffi::integer_transfer, row),
        expected
    );
    assert_eq!(
        call!(portable, portable::ffi::portable_transfer, row),
        expected
    );
    assert_eq!(
        call!(compare, compare::ffi::compare_transfer, row),
        expected
    );
    assert_eq!(call!(lanes, lanes::ffi::lanes_transfer, row), expected);
    assert_eq!(call!(stores, stores::ffi::stores_transfer, row), expected);
    assert_eq!(
        call!(scratch, scratch::ffi::scratch_transfer, row),
        expected
    );
    assert_eq!(
        call!(lanecheck, lanecheck::ffi::lanecheck_transfer, row),
        expected
    );
    assert_eq!(call!(early, early::ffi::early_transfer, row), expected);
    let r = half::transfer(&row[0], &row[1], &row[2]).unwrap();
    assert_eq!([r.a0, r.a1, r.a2, r.a3], expected[0]);
}

fn boundaries() {
    for bit in 0..256 {
        for pattern in 0..16 {
            let mut row = [[0; 4]; 6];
            for k in 0..4 {
                if pattern & (1 << k) != 0 {
                    row[k][bit / 64] = 1u64 << (bit % 64);
                }
            }
            verify(&row);
        }
    }
    let data: [u64; 8] = std::array::from_fn(|i| (i as u64 + 1).wrapping_mul(0xb79af625c4d1ee05));
    macro_rules! shorts {
        ($m:ident, $f:path) => {{
            for delta in 0..=4 {
                for pattern in 0u32..625 {
                    let views: [_; 4] = std::array::from_fn(|i| $m::LaserSlice {
                        ptr: data[if i % 2 == 0 { 0 } else { delta }..].as_ptr(),
                        len: pattern / 5u32.pow(i as u32) % 5,
                    });
                    let [a, b, c, d] = views;
                    let sentinel = $m::Transfer {
                        a0: 1,
                        a1: 2,
                        a2: 3,
                        a3: 4,
                        l0: 5,
                        l1: 6,
                        l2: 7,
                        l3: 8,
                    };
                    let mut out = sentinel;
                    let status = unsafe { $f(a, b, c, d, &mut out) };
                    if pattern == 624 {
                        assert_eq!(status, 0);
                        let n: Bits = data[..4].try_into().unwrap();
                        let defs: Bits = data[delta..delta + 4].try_into().unwrap();
                        assert_eq!(
                            [
                                [out.a0, out.a1, out.a2, out.a3],
                                [out.l0, out.l1, out.l2, out.l3]
                            ],
                            reference(&[n, defs, n, defs, n, defs])
                        );
                    } else {
                        assert_eq!((status, out), (1, sentinel))
                    }
                }
            }
        }};
    }
    shorts!(vector, vector::ffi::vector_transfer);
    shorts!(aligned, aligned::ffi::aligned_transfer);
    shorts!(integer, integer::ffi::integer_transfer);
    shorts!(portable, portable::ffi::portable_transfer);
    shorts!(compare, compare::ffi::compare_transfer);
    shorts!(lanes, lanes::ffi::lanes_transfer);
    shorts!(stores, stores::ffi::stores_transfer);
    shorts!(scratch, scratch::ffi::scratch_transfer);
    shorts!(early, early::ffi::early_transfer);
    shorts!(lanecheck, lanecheck::ffi::lanecheck_transfer);
    shorts!(vector, rust_transfer);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    let check = action == "check";
    if check {
        boundaries();
    }
    for arg in args {
        let p = std::path::Path::new(&arg);
        let name = p.file_stem().unwrap().to_str().unwrap();
        let bytes = std::fs::read(p).unwrap();
        let m = ibex_bc::verify_module_header(&bytes).unwrap();
        let mut rows = Vec::<Row>::new();
        let mut expected = Vec::new();
        for id in 0..m.header.num_functions {
            let f = ibex_aot::analyze::analyze_function(&m, id).unwrap();
            let g = control::analyze::analyze_function(&m, id).unwrap();
            control::analyze::trace(&g, &mut rows);
            expected.push(
                [f.live_in, f.live_after]
                    .map(|v| v.into_iter().map(|s| s.words()).collect::<Vec<_>>()),
            );
        }
        assert!(!rows.is_empty());
        if check {
            for r in &rows {
                verify(r);
                assert_eq!(reference(r), [r[4], r[5]]);
            }
            println!("{} {} transfers", name, rows.len());
        }
        let cargo = || {
            black_box(ibex_aot::emit_c_module(black_box(&bytes)).unwrap());
        };
        let cargo_analysis = || {
            for i in 0..m.header.num_functions {
                black_box(ibex_aot::analyze::analyze_function(black_box(&m), i).unwrap());
            }
        };
        let prepared = (0..m.header.num_functions)
            .map(|i| control::analyze::analyze_function(&m, i).unwrap())
            .collect::<Vec<_>>();
        let live = || {
            for f in black_box(&prepared) {
                black_box(control::analyze::isolated(f));
            }
        };
        let plain = || {
            for row in black_box(&rows) {
                black_box(reference(row));
            }
        };
        let matched = || {
            for row in black_box(&rows) {
                black_box(call!(vector, rust_transfer, row));
            }
        };
        macro_rules! measure {
            ($case:expr,$a:expr,$b:expr) => {
                if !check {
                    pairs::pair(&action, name, $case, $a, $b)
                }
            };
        }
        measure!("rows_control", matched, matched);
        measure!("rows_vector", matched, || {
            for r in black_box(&rows) {
                black_box(call!(vector, vector::ffi::vector_transfer, r));
            }
        });
        measure!("rows_aligned", matched, || {
            for r in black_box(&rows) {
                black_box(call!(aligned, aligned::ffi::aligned_transfer, r));
            }
        });
        measure!("rows_scalar", matched, || {
            for r in black_box(&rows) {
                black_box(call!(integer, integer::ffi::integer_transfer, r));
            }
        });
        measure!("rows_portable", matched, || {
            for r in black_box(&rows) {
                black_box(call!(portable, portable::ffi::portable_transfer, r));
            }
        });
        measure!("rows_inline", plain, || {
            for r in black_box(&rows) {
                black_box(call!(vector, vector::ffi::vector_transfer, r));
            }
        });
        macro_rules! row_case {
            ($m:ident,$target:ident) => {
                measure!(concat!("rows_", stringify!($m)), matched, || {
                    for r in black_box(&rows) {
                        black_box(call!($m, $m::ffi::$target, r));
                    }
                });
            };
        }
        row_case!(early, early_transfer);
        row_case!(lanes, lanes_transfer);
        row_case!(stores, stores_transfer);
        row_case!(scratch, scratch_transfer);
        row_case!(lanecheck, lanecheck_transfer);
        measure!("live_noise", live, live);
        measure!("analysis_noise", cargo_analysis, cargo_analysis);
        measure!("emit_noise", cargo, cargo);
        macro_rules! evaluate {
            ($k:ident) => {{
                use $k::analyze as a;
                let all = (0..m.header.num_functions)
                    .map(|i| a::analyze_function(&m, i).unwrap())
                    .collect::<Vec<_>>();
                if check {
                    a::exception_case();
                    a::self_edge();
                    for (f, result) in all.iter().zip(&expected) {
                        let (x, y, map) = a::isolated(f);
                        assert_eq!((&x, &y, &map), (&f.live_in, &f.live_after, &f.pc_to_idx));
                        for (got, want) in [&x, &y].iter().zip(result) {
                            assert_eq!(got.iter().map(|s| s.words()).collect::<Vec<_>>(), *want);
                        }
                    }
                    let c = $k::emit_c_module(&bytes).unwrap();
                    assert!(c == ibex_aot::emit_c_module(&bytes).unwrap());
                    println!("{} same C {} {}", name, stringify!($k), c.len());
                } else {
                    measure!(concat!("live_", stringify!($k)), live, || {
                        for f in black_box(&all) {
                            black_box(a::isolated(f));
                        }
                    });
                    measure!(concat!("analysis_", stringify!($k)), cargo_analysis, || {
                        for i in 0..m.header.num_functions {
                            black_box(a::analyze_function(black_box(&m), i).unwrap());
                        }
                    });
                    measure!(concat!("emit_", stringify!($k)), cargo, || {
                        black_box($k::emit_c_module(black_box(&bytes)).unwrap());
                    });
                }
            }};
        }
        evaluate!(control);
        evaluate!(kvec);
        evaluate!(kint);
        evaluate!(kplain);
        evaluate!(khalf);
        evaluate!(borrowed);
        evaluate!(rustborrow);
        evaluate!(rustsimd);
        evaluate!(kaligned);
        evaluate!(kcombo);
        evaluate!(rustthin);
        evaluate!(klanes);
        evaluate!(kstores);
        evaluate!(rustneon);
        evaluate!(kearly);
        // Match the successor policy on each side. Keep the Cargo comparisons.
        macro_rules! direct {
            ($rust:ident,$k:ident) => {
                direct!($rust, $k, "direct");
            };
            ($rust:ident, $k:ident,$label:literal) => {{
                use $k::analyze as k;
                use $rust::analyze as r;
                let ra = (0..m.header.num_functions)
                    .map(|i| r::analyze_function(&m, i).unwrap())
                    .collect::<Vec<_>>();
                let ka = (0..m.header.num_functions)
                    .map(|i| k::analyze_function(&m, i).unwrap())
                    .collect::<Vec<_>>();
                measure!(
                    concat!("live_", $label, "_", stringify!($k)),
                    || {
                        for f in black_box(&ra) {
                            black_box(r::isolated(f));
                        }
                    },
                    || {
                        for f in black_box(&ka) {
                            black_box(k::isolated(f));
                        }
                    }
                );
                measure!(
                    concat!("analysis_", $label, "_", stringify!($k)),
                    || {
                        for i in 0..m.header.num_functions {
                            black_box(r::analyze_function(black_box(&m), i).unwrap());
                        }
                    },
                    || {
                        for i in 0..m.header.num_functions {
                            black_box(k::analyze_function(black_box(&m), i).unwrap());
                        }
                    }
                );
                measure!(
                    concat!("emit_", $label, "_", stringify!($k)),
                    || {
                        black_box($rust::emit_c_module(black_box(&bytes)).unwrap());
                    },
                    || {
                        black_box($k::emit_c_module(black_box(&bytes)).unwrap());
                    }
                );
            }};
        }
        direct!(rustsimd, kvec);
        direct!(rustsimd, kint);
        direct!(rustborrow, borrowed);
        direct!(rustborrow, kaligned);
        direct!(rustborrow, kcombo);
        direct!(rustborrow, klanes);
        direct!(rustborrow, kstores);
        direct!(rustborrow, rustthin);
        direct!(kcombo, klanes, "integer");
        direct!(kcombo, kstores, "integer");
        direct!(rustborrow, rustneon);
        direct!(rustborrow, kearly);
        direct!(rustneon, klanes, "neon");
        direct!(rustneon, kstores, "neon");
        direct!(rustneon, kearly, "neon");
        direct!(rustthin, klanes, "thin");
        direct!(rustthin, kstores, "thin");
        direct!(rustthin, kearly, "thin");
        direct!(kcombo, kearly, "integer");
    }
}
