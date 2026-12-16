// A table at the real JNI offsets. Record arguments at the foreign boundary,
// including embedded NULs, full handles, cleanup order and Java status.
use exact_text_android::*;
use std::{
    cell::RefCell,
    ffi::{CStr, c_char, c_void},
    ptr, slice,
};
type Table = *const *const *const c_void;
type Obj = *mut c_void;
const H: u64 = 0x100000000;
#[derive(Default)]
struct Host {
    env: usize,
    vm: usize,
    fault: u32,
    check: u32,
    strings: u32,
    calls: u32,
    method: u64,
    len: i32,
    data: Vec<u32>,
    wire: Vec<u8>,
    log: Vec<Vec<u64>>,
}
thread_local! {static HOST:RefCell<Host>=RefCell::default();}
fn host<T>(f: impl FnOnce(&mut Host) -> T) -> T {
    HOST.with_borrow_mut(f)
}
fn bytes(b: &[u8]) -> Vec<u64> {
    b.iter().map(|&x| x as u64).collect()
}
impl Host {
    fn event(&mut self, env: Table, slot: u64, ans: u64, args: &[u64]) -> u64 {
        assert_eq!(env as usize, if slot == 6 { self.vm } else { self.env });
        let mut row = vec![slot, ans, 0];
        row.extend_from_slice(args);
        self.log.push(row);
        ans
    }
    fn reference(&mut self, env: Table, slot: u64, id: u32, args: &[u64]) -> Obj {
        let a = if self.fault == id { 0 } else { H + id as u64 };
        self.event(env, slot, a, args) as Obj
    }
}
extern "C" fn class(e: Table, o: Obj) -> Obj {
    host(|h| h.reference(e, 31, 10, &[o as u64]))
}
extern "C" fn global(e: Table, o: Obj) -> Obj {
    host(|h| h.reference(e, 21, 14, &[o as u64]))
}
extern "C" fn del_local(e: Table, o: Obj) {
    host(|h| h.event(e, 23, 0, &[o as u64]));
}
extern "C" fn del_global(e: Table, o: Obj) {
    host(|h| h.event(e, 22, 0, &[o as u64]));
}
extern "C" fn clear(e: Table) {
    host(|h| h.event(e, 17, 0, &[]));
}
extern "C" fn check(e: Table) -> u8 {
    host(|h| {
        h.check += 1;
        h.event(e, 228, if h.fault == 100 + h.check { 2 } else { 0 }, &[]) as u8
    })
}
extern "C" fn lookup(e: Table, o: Obj, n: *const c_char, s: *const c_char) -> Obj {
    host(|h| {
        let name = unsafe { CStr::from_ptr(n) }.to_bytes_with_nul();
        let sig = unsafe { CStr::from_ptr(s) }.to_bytes_with_nul();
        let mut args = vec![o as u64, name.len() as u64];
        args.extend(bytes(name));
        args.extend(bytes(sig));
        let id = match name {
            b"shapeRun\0" => 11,
            b"fontMetrics\0" => 12,
            b"wordBoundaries\0" => 13,
            _ => panic!(),
        };
        h.reference(e, 33, id, &args)
    })
}
extern "C" fn get_env(vm: Table, p: *mut Obj, v: i32) -> i32 {
    host(|h| {
        h.calls += 1;
        let failure = h.fault == 200 + h.calls;
        let null = h.fault == 210 + h.calls;
        unsafe { *p = if null { ptr::null_mut() } else { h.env as Obj } };
        h.event(vm, 6, if null { 0 } else { 2 }, &[v as u64]);
        let code = if failure { -2i32 } else { 0 };
        h.log.last_mut().unwrap()[2] = code as u32 as u64;
        code
    })
}
extern "C" fn string(e: Table, p: *const u16, n: i32) -> Obj {
    host(|h| {
        assert_eq!(p.is_null(), n == 0);
        let s = if n == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(p, n as usize) }
        };
        h.strings += 1;
        h.reference(
            e,
            163,
            20 + h.strings,
            &s.iter().map(|&x| x as u64).collect::<Vec<_>>(),
        )
    })
}
extern "C" fn call(e: Table, o: Obj, m: Obj, p: *const u64) -> Obj {
    host(|h| {
        // Read only the active member of each stock jvalue union.
        let id = m as u64 - H;
        let fields: &[u8] = match id {
            11 => &[8, 4, 4, 8, 4, 4, 1, 8],
            12 => &[8, 4, 4],
            13 => &[8, 8],
            _ => panic!(),
        };
        let mut args = vec![o as u64, m as u64];
        for (i, width) in fields.iter().enumerate() {
            let a = unsafe { p.byte_add(i * 8) };
            args.push(unsafe {
                match width {
                    8 => a.read_unaligned(),
                    4 => a.cast::<u32>().read_unaligned() as u64,
                    _ => a.cast::<u8>().read() as u64,
                }
            });
        }
        h.method = id;
        h.reference(e, 36, 20 + id as u32, &args)
    })
}
extern "C" fn length(e: Table, o: Obj) -> i32 {
    host(|h| {
        let n = if h.len != i32::MAX {
            h.len
        } else if h.method == 11 {
            h.wire.len() as i32
        } else {
            h.data.len() as i32
        };
        h.event(e, 171, n as u32 as u64, &[o as u64]) as i32
    })
}
macro_rules! region {
    ($name:ident,$ty:ty,$slot:literal,$src:ident) => {
        extern "C" fn $name(e: Table, o: Obj, start: i32, n: i32, p: *mut $ty) {
            host(|h| {
                assert_eq!(start, 0);
                assert!(n > 0 && n as usize <= h.$src.len());
                h.event(e, $slot, 0, &[o as u64, n as u64]);
                unsafe { ptr::copy_nonoverlapping(h.$src.as_ptr().cast::<$ty>(), p, n as usize) }
            })
        }
    };
}
region!(byte_region, i8, 200, wire);
region!(int_region, i32, 203, data);
region!(float_region, f32, 205, data);

fn tables() -> ([*const c_void; 229], [*const c_void; 7]) {
    let mut e = [ptr::null(); 229];
    let mut v = [ptr::null(); 7];
    v[6] = get_env as _;
    e[17] = clear as _;
    e[21] = global as _;
    e[22] = del_global as _;
    e[23] = del_local as _;
    e[31] = class as _;
    e[33] = lookup as _;
    e[36] = call as _;
    e[163] = string as _;
    e[171] = length as _;
    e[200] = byte_region as _;
    e[203] = int_region as _;
    e[205] = float_region as _;
    e[228] = check as _;
    (e, v)
}

#[derive(Debug)]
struct Case {
    fault: u32,
    level: i32,
    size: u32,
    weight: u16,
    rtl: bool,
    start: usize,
    len: usize,
    strings: [String; 3],
    wire: Vec<u8>,
    data: Vec<u32>,
    limit: i32,
}
type Trace = Vec<Vec<Vec<u64>>>;
fn record(trace: &mut Trace, input: [u64; 6], text: [&str; 3], mut result: Vec<u64>) {
    host(|h| {
        // Only fallback arithmetic is allowed to vary in NaN sign/payload.
        // Array copies, argument slots and wire words retain their exact bits.
        if input[0] == 2 && !h.log.iter().any(|event| event[0] == 171) {
            for word in &mut result {
                if f32::from_bits(u32::try_from(*word).unwrap()).is_nan() {
                    *word = 0x7fc00000;
                }
            }
        }
        let mut row = vec![input.to_vec()];
        row.extend(text.map(|s| bytes(s.as_bytes())));
        row.push(result);
        row.append(&mut h.log);
        trace.push(row);
    })
}
macro_rules! exercise {
    ($fun:ident,$api:ident,$module:ident) => {
        fn $fun(case: &Case, env: Table, vm: Table) -> Trace {
            use $api::AndroidShaperBridge as _;
            let f = case.fault;
            host(|h| {
                *h = Host {
                    env: env as usize,
                    vm: vm as usize,
                    fault: f,
                    len: case.limit,
                    data: case.data.clone(),
                    wire: case.wire.clone(),
                    ..Host::default()
                }
            });
            let mut trace = Vec::new();
            let local = if f == 3 { 0 } else { H + 3 };
            let b = unsafe {
                $module::JniAndroidShaperBridge::new(
                    if f == 1 { ptr::null() } else { vm },
                    if f == 2 { ptr::null() } else { env },
                    local as Obj,
                    case.level,
                )
            };
            let version = b.as_ref().map(|x| x.provider_version()).unwrap_or_default();
            record(
                &mut trace,
                [
                    0,
                    (f != 1) as u64,
                    2 * (f != 2) as u64,
                    local,
                    case.level as u32 as u64,
                    0,
                ],
                [""; 3],
                bytes(version.as_bytes()),
            );
            if let Some(mut b) = b {
                let [ctx, face, lang] = case.strings.each_ref().map(String::as_str);
                let size = f32::from_bits(case.size);
                let r = b.shape_run(&$api::HostShapeRequest {
                    context: ctx,
                    target_utf16_start: case.start,
                    target_utf16_len: case.len,
                    face_key: face,
                    size,
                    weight: case.weight,
                    rtl: case.rtl,
                    lang_tag: lang,
                });
                let mut run = vec![r.total_advance.to_bits() as u64];
                for g in r.glyphs {
                    run.extend([
                        g.id as u64,
                        g.face_key.len() as u64,
                        g.advance.to_bits() as u64,
                        g.x_offset.to_bits() as u64,
                        g.y_offset.to_bits() as u64,
                        g.utf16_index as u64,
                    ]);
                    run.extend(bytes(g.face_key.as_bytes()));
                }
                record(
                    &mut trace,
                    [
                        1,
                        case.start as u64,
                        case.len as u64,
                        case.size as u64,
                        case.weight as u64,
                        case.rtl as u64,
                    ],
                    [ctx, face, lang],
                    run,
                );
                let m = b.font_metrics(face, size, case.weight);
                record(
                    &mut trace,
                    [2, 0, 0, case.size as u64, case.weight as u64, 0],
                    [face, "", ""],
                    [
                        m.ascent,
                        m.descent,
                        m.line_gap,
                        m.x_height,
                        m.alphabetic_baseline,
                        m.ideographic_baseline,
                        m.hanging_baseline,
                    ]
                    .map(|x| x.to_bits() as u64)
                    .to_vec(),
                );
                let w = b.word_boundaries(ctx, lang);
                let mut words = vec![w.is_some() as u64];
                words.extend(w.unwrap_or_default().into_iter().map(|x| x as u64));
                record(&mut trace, [3, 0, 0, 0, 0, 0], [ctx, lang, ""], words);
                drop(b);
                record(&mut trace, [4, 0, 0, 0, 0, 0], [""; 3], vec![]);
            }
            trace
        }
    };
}
exercise!(stock, exact_text_android, original);
#[cfg(compare)]
use ta_adapter::jni as port;
#[cfg(compare)]
exercise!(actual, ta_adapter, port);

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
const SPECIAL: [u32; 10] = [
    0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc12345, 0xff812345, 1, 0x80000001, 0x7f7fffff,
    0x41480000,
];
fn generate(i: usize, seed: &mut u32) -> Case {
    let mut strings = std::array::from_fn(|_| {
        let mut s = String::new();
        for _ in 0..(next(seed) >> 29) {
            s.push(char::from_u32(next(seed) % 0x110000).unwrap_or('\u{fffd}'));
        }
        s
    });
    if i % 4 == 0 {
        strings[0] = "a\0\r\n\u{7ff}\u{800}\u{ffff}\u{10000}\u{10ffff}".into();
        strings[2].clear()
    }
    let mut wire = Vec::new();
    let mut data: Vec<u32> = (0..(5 + (next(seed) >> 29))).map(|_| next(seed)).collect();
    let mut size = next(seed);
    if i < 100 {
        size = SPECIAL[i % 10];
        for j in 0..4 {
            data[j] = SPECIAL[(i + j) % 10]
        }
        data.extend([0, 1, 1, 0x7fffffff, 0x80000000, 0xffffffff]);
    }
    wire.extend(data[0].to_le_bytes());
    wire.extend(1u32.to_le_bytes());
    let face = strings[1].as_bytes();
    wire.extend((face.len() as u16).to_le_bytes());
    wire.extend(face);
    wire.extend(1u32.to_le_bytes());
    wire.extend(next(seed).to_le_bytes());
    wire.extend(0u16.to_le_bytes());
    for x in &data[1..5] {
        wire.extend(x.to_le_bytes());
    }
    if i % 5 == 1 {
        wire.truncate(wire.len() - 1)
    }
    if i % 5 == 2 {
        let j = (next(seed) as usize) % wire.len();
        wire[j] ^= 0xff
    }
    Case {
        fault: 0,
        level: next(seed) as i32,
        size,
        weight: next(seed) as u16,
        rtl: i % 2 == 0,
        start: (1usize << 36) + next(seed) as usize,
        len: usize::MAX - i,
        strings,
        wire,
        data,
        limit: i32::MAX,
    }
}
fn main() {
    let (et, vt) = tables();
    let (env, vm) = (&et.as_ptr(), &vt.as_ptr());
    let mut seed = 0x9cd43210;
    let mut faults = vec![
        0, 1, 2, 3, 10, 11, 12, 13, 14, 21, 22, 23, 24, 25, 26, 31, 32, 33,
    ];
    faults.extend(101..=114);
    faults.extend(201..=204);
    faults.extend(211..=214);
    let count: usize = std::env::args()
        .nth(1)
        .unwrap_or_default()
        .parse()
        .unwrap_or(0);
    let mut sessions = 0;
    let mut events = 0;
    for i in 0..(faults.len() + 30 + count) {
        let mut c = generate(i, &mut seed);
        if i < faults.len() {
            c.fault = faults[i]
        } else if i < faults.len() + 30 {
            let j = i - faults.len();
            c.level = [0, -1, i32::MIN, i32::MAX, 9, 10, -10, 99, 100, -100][j % 10];
            if j < 10 {
                c.fault = 202
            } else if j < 20 {
                c.limit = [i32::MIN, -1, 0, 1, 2, 3, 4, 5, 0, 4][j % 10]
            } else {
                c.limit = 4;
                c.weight = if j % 2 == 0 { 0 } else { 65535 }
            }
        } else {
            if i % 11 == 0 {
                c.fault = 202
            }
            if i % 23 == 0 {
                c.limit = 3
            }
            if i % 29 == 0 {
                c.limit = -1
            }
            if i % 31 == 0 {
                c.fault = 110
            }
            if i % 37 == 0 {
                c.fault = 33
            }
            if i % 41 == 0 {
                c.fault = 31
            }
            if i % 43 == 0 {
                c.fault = 21
            }
        }
        let expected = stock(&c, env, vm);
        if count == 0 {
            println!("[{:?},{:?},{:?}]", c.wire, c.data, expected)
        }
        #[cfg(compare)]
        {
            let got = actual(&c, env, vm);
            assert_eq!(expected, got, "case {i}: {c:?}");
        }
        if i >= faults.len() + 30 {
            assert_eq!(expected.len(), 5);
            sessions += 1;
        }
        events += expected.iter().map(|r| r.len() - 5).sum::<usize>();
    }
    if count != 0 {
        println!("{sessions} {events}")
    }
}
