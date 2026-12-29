// One driver for all sides. It opens the libraries and calls the same C functions in each.
//   race check S R C      same answers, also for bad input
//   race stop LIB WHICH   one call that has to end the process
//   race time CSV all|NAME,NAME NAME=LIB ...   the race
//   race count CSV all|NAME,NAME NAME=LIB ...   instructions and cycles of a call, by the counters of the processor
use std::ffi::{CString, c_char, c_int, c_void};
use std::hint::black_box;
use std::io::Write;
use std::time::Instant;

unsafe extern "C" {
    fn dlopen(p: *const c_char, m: c_int) -> *mut c_void;
    fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
    fn clock_gettime_nsec_np(c: c_int) -> u64;
    fn pthread_set_qos_class_self_np(q: u32, p: c_int) -> c_int;
}
const THREAD_CPU: c_int = 16;

unsafe extern "C" { fn proc_pid_rusage(pid: c_int, flavor: c_int, to: *mut u64) -> c_int; }
fn counters() -> (u64, u64) {                       // instructions and cycles of this process so far
    let mut r = [0u64; 64];
    unsafe { proc_pid_rusage(std::process::id() as c_int, 4, r.as_mut_ptr()) };
    (r[31], r[32])
}

macro_rules! lib {
    ($($name:ident: fn($($a:ty),*) $(-> $r:ty)?;)*) => {
        #[allow(non_snake_case)]
        struct Lib { $($name: unsafe extern "C" fn($($a),*) $(-> $r)?,)* }
        impl Lib {
            fn open(path: &str) -> Lib {
                unsafe {
                    let p = CString::new(path).unwrap();
                    let h = dlopen(p.as_ptr(), 2);
                    if h.is_null() { panic!("{}", std::ffi::CStr::from_ptr(dlerror()).to_string_lossy()); }
                    Lib { $($name: {
                        let n = CString::new(stringify!($name)).unwrap();
                        let f = dlsym(h, n.as_ptr());
                        assert!(!f.is_null(), "no {}", stringify!($name));
                        std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($a),*) $(-> $r)?>(f)
                    },)* }
                }
            }
        }
    };
}
lib! {
    sum: fn(*const u32, u32) -> u32;
    search: fn(*const u64, u32, *const u64, u32) -> u64;
    hash: fn(*const u8, u32) -> u64;
    sort: fn(*mut u32, u32);
    varint: fn(*const u8, u32, *mut u32, u32, *mut u32) -> u32;
    table: fn(*const u64, u32, *const u64, u32, *const u64, u32, *mut u32) -> u64;
    utf8: fn(*const u8, u32) -> bool;
    base64: fn(*const u8, u32, *mut u8, u32, *mut u32) -> u32;
    sieve: fn(*mut u64, u32, u32) -> u32;
    tree: fn(*const u32, u32, *mut u64) -> u32;
    lz: fn(*const u8, u32, *mut u8, u32, *mut u32) -> u32;
    split: fn(*const u8, u32, *mut [u64; 3]);
    split_count: fn(*const [u64; 3]) -> u32;
    split_copy: fn(*const [u64; 3], *mut [u32; 2], u32);
    end_list_Range: fn(*mut [u64; 3]);
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ z >> 30).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ z >> 27).wrapping_mul(0x94d049bb133111eb);
        z ^ z >> 31
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
    fn bytes(&mut self, n: usize) -> Vec<u8> { (0..n).map(|_| self.next() as u8).collect() }
}

struct Inputs {
    words: Vec<u32>,
    sorted: Vec<u64>,
    keys: Vec<u64>,
    bytes: Vec<u8>,
    varints: Vec<u8>,
    varint_values: Vec<u32>,
    table_keys: Vec<u64>,
    table_values: Vec<u64>,
    asked: Vec<u64>,
    text: Vec<u8>,
    parents: Vec<u32>,
    lz: Vec<u8>,
    lz_plain: Vec<u8>,
    csv: Vec<u8>,
}
fn leb(mut v: u32, to: &mut Vec<u8>) {
    while v > 127 { to.push(v as u8 | 128); v >>= 7; }
    to.push(v as u8);
}
fn make_text(r: &mut Rng, n: usize) -> Vec<u8> {
    let mut s = String::new();
    while s.len() + 4 <= n {
        s.push(match r.below(20) {
            0..14 => (32 + r.below(95)) as u8 as char,
            14..17 => char::from_u32(0x80 + r.below(0x780) as u32).unwrap(),
            17..19 => char::from_u32(0x3000 + r.below(0x5000) as u32).unwrap(),
            _ => char::from_u32(0x1f300 + r.below(0x500) as u32).unwrap(),
        });
    }
    while s.len() < n { s.push('.'); }
    s.into_bytes()
}
fn make_lz(r: &mut Rng, n: usize) -> (Vec<u8>, Vec<u8>) {
    let (mut c, mut p) = (Vec::new(), Vec::new());
    while p.len() < n {
        let left = n - p.len();
        if p.len() < 4 || left < 3 || r.below(2) == 0 {
            let k = (1 + r.below(24) as usize).min(left);
            c.push(k as u8 - 1);
            for _ in 0..k { let b = r.next() as u8; c.push(b); p.push(b); }
        } else {
            let most = if r.below(4) == 0 { 128 } else { 16 };
            let k = (3 + r.below(most) as usize).min(left);
            let far = if r.below(4) == 0 { 16 } else { 65535 };
            let back = 1 + r.below(far.min(p.len() as u64)) as usize;
            c.push(128 | (k as u8 - 3));
            c.push(back as u8);
            c.push((back >> 8) as u8);
            for _ in 0..k { p.push(p[p.len() - back]); }
        }
    }
    (c, p)
}
fn make_csv(r: &mut Rng, n: usize) -> Vec<u8> {
    let mut t = Vec::new();
    while t.len() < n {
        for _ in 0..r.below(12) { t.push(b'a' + r.below(26) as u8); }
        t.push(if r.below(6) == 0 { b'\n' } else { b',' });
    }
    t.truncate(n);
    t
}
fn make() -> Inputs {
    let mut r = Rng(7);
    let mut sorted: Vec<u64> = (0..100_000).map(|_| r.next()).collect();
    sorted.sort();
    let keys = (0..10_000).map(|i| if i % 2 == 0 { sorted[r.below(100_000) as usize] } else { r.next() }).collect();
    let varint_values: Vec<u32> = (0..50_000).map(|_| (r.next() as u32) >> r.below(32)).collect();
    let mut varints = Vec::new();
    for &v in &varint_values { leb(v, &mut varints); }
    let table_keys: Vec<u64> = (0..50_000).map(|_| r.next()).collect();
    let asked = (0..100_000).map(|_| if r.below(2) == 0 { table_keys[r.below(50_000) as usize] } else { r.next() }).collect();
    let (lz, lz_plain) = make_lz(&mut r, 256 << 10);
    Inputs {
        words: (0..100_000).map(|_| r.next() as u32).collect(),
        bytes: r.bytes(64 << 10),
        text: make_text(&mut r, 64 << 10),
        parents: (0..50_000).map(|i: u64| if i == 0 { 0 } else { r.below(i) as u32 }).collect(),
        csv: make_csv(&mut r, 64 << 10),
        table_values: (0..50_000).map(|_| r.next()).collect(),
        sorted, keys, varints, varint_values, table_keys, asked, lz, lz_plain,
    }
}

// Each answers with everything that C can see of the call.
impl Lib {
    fn c_sum(&self, x: &[u32]) -> u32 { unsafe { (self.sum)(x.as_ptr(), x.len() as u32) } }
    fn c_search(&self, x: &[u64], k: &[u64]) -> u64 { unsafe { (self.search)(x.as_ptr(), x.len() as u32, k.as_ptr(), k.len() as u32) } }
    fn c_hash(&self, b: &[u8]) -> u64 { unsafe { (self.hash)(b.as_ptr(), b.len() as u32) } }
    fn c_sort(&self, x: &mut [u32]) { unsafe { (self.sort)(x.as_mut_ptr(), x.len() as u32) } }
    fn c_varint(&self, b: &[u8], out: &mut [u32]) -> (u32, u32) {
        let mut n = 77;
        let why = unsafe { (self.varint)(b.as_ptr(), b.len() as u32, out.as_mut_ptr(), out.len() as u32, &mut n) };
        (why, n)
    }
    fn c_table(&self, k: &[u64], v: &[u64], a: &[u64]) -> (u64, u32) {
        let mut n = 77;
        let t = unsafe { (self.table)(k.as_ptr(), k.len() as u32, v.as_ptr(), v.len() as u32, a.as_ptr(), a.len() as u32, &mut n) };
        (t, n)
    }
    fn c_utf8(&self, b: &[u8]) -> bool { unsafe { (self.utf8)(b.as_ptr(), b.len() as u32) } }
    fn c_base64(&self, b: &[u8], out: &mut [u8]) -> (u32, u32) {
        let mut n = 77;
        let why = unsafe { (self.base64)(b.as_ptr(), b.len() as u32, out.as_mut_ptr(), out.len() as u32, &mut n) };
        (why, n)
    }
    fn c_sieve(&self, bits: &mut [u64], limit: u32) -> u32 { unsafe { (self.sieve)(bits.as_mut_ptr(), bits.len() as u32, limit) } }
    fn c_tree(&self, p: &[u32]) -> (u32, u64) {
        let mut n = 77;
        let why = unsafe { (self.tree)(p.as_ptr(), p.len() as u32, &mut n) };
        (why, n)
    }
    fn c_lz(&self, b: &[u8], out: &mut [u8]) -> (u32, u32) {
        let mut n = 77;
        let why = unsafe { (self.lz)(b.as_ptr(), b.len() as u32, out.as_mut_ptr(), out.len() as u32, &mut n) };
        (why, n)
    }
    fn c_split(&self, b: &[u8]) -> Vec<[u32; 2]> {
        let mut h = [0u64; 3];
        unsafe {
            (self.split)(b.as_ptr(), b.len() as u32, &mut h);
            let mut all = vec![[9, 9]; (self.split_count)(&h) as usize];
            (self.split_copy)(&h, all.as_mut_ptr(), all.len() as u32);
            (self.end_list_Range)(&mut h);
            all
        }
    }
}

fn check(libs: &[Lib]) {
    let d = make();
    let (mut cases, mut bad) = (0u64, 0u64);
    macro_rules! same {
        ($what:expr, $f:expr) => {{
            let f = $f;
            let first = f(&libs[0]);
            for (k, l) in libs.iter().enumerate().skip(1) { assert!(first == f(l), "{} differs on side {k}", $what); }
            cases += 1;
            first
        }};
    }
    // whole inputs, against something that is not ours where there is one
    let total = same!("sum", |l: &Lib| l.c_sum(&d.words));
    assert_eq!(total, d.words.iter().fold(0u32, |a, &b| a.wrapping_add(b)));
    let places = same!("search", |l: &Lib| l.c_search(&d.sorted, &d.keys));
    assert_eq!(places, d.keys.iter().map(|k| d.sorted.binary_search(k).unwrap_or(d.sorted.len()) as u64).sum::<u64>());
    same!("hash", |l: &Lib| l.c_hash(&d.bytes));
    assert_eq!(libs[0].c_hash(b"a"), 0xaf63dc4c8601ec8c);
    let sorted = same!("sort", |l: &Lib| { let mut x = d.words.clone(); l.c_sort(&mut x); x });
    let mut std_sorted = d.words.clone();
    std_sorted.sort();
    assert!(sorted == std_sorted);
    let got = same!("varint", |l: &Lib| { let mut o = vec![0; 50_000]; (l.c_varint(&d.varints, &mut o), o) });
    assert!(got == ((0, 50_000), d.varint_values.clone()));
    let got = same!("table", |l: &Lib| l.c_table(&d.table_keys, &d.table_values, &d.asked));
    let map: std::collections::HashMap<u64, u64> = d.table_keys.iter().copied().zip(d.table_values.iter().copied()).collect();
    assert_eq!(got.0, d.asked.iter().filter_map(|k| map.get(k)).fold(0u64, |a, b| a.wrapping_add(*b)));
    assert_eq!(got.1 as usize, d.asked.iter().filter(|k| !map.contains_key(k)).count());
    assert!(same!("utf8", |l: &Lib| l.c_utf8(&d.text)));
    let got = same!("base64", |l: &Lib| { let mut o = vec![0; 65536]; (l.c_base64(&d.bytes[..48 << 10], &mut o), o) });
    assert_eq!(got.0, (0, 65536));
    let got = same!("base64", |l: &Lib| { let mut o = vec![0; 8]; (l.c_base64(b"light", &mut o), o) });
    assert_eq!(got.1, b"bGlnaHQ=");
    let got = same!("sieve", |l: &Lib| { let mut b = vec![5; 15_625]; (l.c_sieve(&mut b, 1_000_000), b) });
    assert_eq!(got.0, 78_498);
    assert_eq!(same!("tree", |l: &Lib| l.c_tree(&d.parents)).0, 0);
    let got = same!("tree", |l: &Lib| l.c_tree(&[0, 0, 0, 1, 1, 2]));
    assert_eq!(got.1, [0u64, 1, 3, 4, 2, 5].iter().fold(0, |a, b| a * 31 + b));
    let got = same!("lz", |l: &Lib| { let mut o = vec![0; 256 << 10]; (l.c_lz(&d.lz, &mut o), o) });
    assert!(got == ((0, 256 << 10), d.lz_plain.clone()));
    let got = same!("split", |l: &Lib| l.c_split(&d.csv));
    let mut parts: Vec<&[u8]> = d.csv.split(|&b| b == b',' || b == b'\n').collect();
    if parts.last().unwrap().is_empty() { parts.pop(); }
    assert!(got.iter().map(|r| &d.csv[r[0] as usize..r[1] as usize]).eq(parts.iter().copied()));

    // small and broken inputs
    let mut r = Rng(99);
    let mut whys = [[0u64; 8]; 12];
    for round in 0..40_000u64 {
        let n = r.below(40) as usize;
        let few: Vec<u32> = (0..n).map(|_| (r.next() as u32) >> r.below(32)).collect();
        same!("sum", |l: &Lib| l.c_sum(&few));
        same!("sort", |l: &Lib| { let mut x = few.clone(); l.c_sort(&mut x); x });
        let mut some: Vec<u64> = (0..n).map(|_| r.below(60)).collect();
        let ask: Vec<u64> = (0..8).map(|_| r.below(62)).collect();
        same!("table", |l: &Lib| l.c_table(&some, &some.iter().map(|k| k * 7).collect::<Vec<_>>(), &ask));
        some.sort();
        some.dedup();
        same!("search", |l: &Lib| l.c_search(&some, &ask));
        let mut b = Vec::new();
        for &v in &few { leb(v, &mut b); }
        if round % 2 == 0 && !b.is_empty() {
            for _ in 0..1 + r.below(3) { let at = r.below(b.len() as u64) as usize; b[at] = r.next() as u8; }
            b.truncate(1 + r.below(b.len() as u64) as usize);
        }
        let room = if round % 5 == 0 { r.below(n as u64 + 1) as usize } else { b.len() };
        let got = same!("varint", |l: &Lib| { let mut o = vec![0; room]; (l.c_varint(&b, &mut o), o) });
        whys[4][got.0.0 as usize] += 1;
        same!("hash", |l: &Lib| l.c_hash(&b));
        let mut t = make_text(&mut r, n);
        if round % 2 == 0 && n > 0 {
            for _ in 0..1 + r.below(2) {
                let at = r.below(n as u64) as usize;
                t[at] = [0x80, 0xc1, 0xc2, 0xe0, 0xed, 0xf0, 0xf4, 0xf5, 0xbf, 0x9f, 0xa0, 0x8f, 0x90][r.below(13) as usize];
            }
        }
        let fine = same!("utf8", |l: &Lib| l.c_utf8(&t));
        assert_eq!(fine, std::str::from_utf8(&t).is_ok());
        whys[6][!fine as usize] += 1;
        let need = n.div_ceil(3) * 4;
        let room = if round % 3 == 0 { r.below(need as u64 + 1) as usize } else { need };
        let got = same!("base64", |l: &Lib| { let mut o = vec![0; room]; (l.c_base64(&t, &mut o), o) });
        whys[7][got.0.0 as usize] += 1;
        let limit = r.below(2000) as u32;
        same!("sieve", |l: &Lib| { let mut b = vec![3; 32]; (l.c_sieve(&mut b, limit), b) });
        let mut p: Vec<u32> = (0..n as u64).map(|i| if i == 0 { r.next() as u32 } else { r.below(i) as u32 }).collect();
        if round % 2 == 0 && n > 1 { let at = 1 + r.below(n as u64 - 1) as usize; p[at] = at as u32 + if r.below(2) == 0 { 0 } else { r.below(1 << 31) as u32 }; }
        let got = same!("tree", |l: &Lib| l.c_tree(&p));
        whys[9][got.0 as usize] += 1;
        let (mut c, plain) = make_lz(&mut r, n);
        if round % 2 == 0 && !c.is_empty() {
            for _ in 0..1 + r.below(3) { let at = r.below(c.len() as u64) as usize; c[at] = r.next() as u8; }
            c.truncate(1 + r.below(c.len() as u64) as usize);
        }
        let room = if round % 5 == 0 { r.below(n as u64 + 1) as usize } else { plain.len() };
        let got = same!("lz", |l: &Lib| { let mut o = vec![0; room]; (l.c_lz(&c, &mut o), o) });
        whys[10][got.0.0 as usize] += 1;
        let csv = make_csv(&mut r, n);
        same!("split", |l: &Lib| l.c_split(&csv));
    }
    for (k, w) in whys.iter().enumerate() {
        bad += w[1..].iter().sum::<u64>();
        if w[1..].iter().any(|&x| x > 0) { println!("{}: fine {}, by reason {:?}", NAMES[k], w[0], &w[1..]); }
    }
    println!("{cases} calls had the same answers on {} sides, {bad} of them for bad input", libs.len());
}

const NAMES: [&str; 12] = ["sum", "search", "hash", "sort", "varint", "table", "utf8", "base64", "sieve", "tree", "lz", "split"];

fn race(csv: &str, which: &str, sides: &[(&str, Lib)]) {
    unsafe { pthread_set_qos_class_self_np(0x21, 0) };
    let d = make();
    let mut words = vec![0u32; 100_000];
    let mut bytes = vec![0u8; 256 << 10];
    let mut bits = vec![0u64; 15_625];
    let mut file = std::fs::File::create(csv).unwrap();
    let counting = std::env::args().nth(1).unwrap() == "count";
    writeln!(file, "{}", if counting { "program,round,side,instructions,cycles" } else { "program,round,side,place,reps,cpu_ns,wall_ns" }).unwrap();
    for (k, name) in NAMES.iter().enumerate() {
        if which != "all" && !which.split(',').any(|w| w == *name) { continue; }
        let mut once = |l: &Lib| -> u64 {
            match k {
                0 => l.c_sum(&d.words) as u64,
                1 => l.c_search(&d.sorted, &d.keys),
                2 => l.c_hash(&d.bytes),
                3 => { words.copy_from_slice(&d.words); l.c_sort(&mut words); words[500] as u64 }
                4 => l.c_varint(&d.varints, &mut words).1 as u64,
                5 => l.c_table(&d.table_keys, &d.table_values, &d.asked).0,
                6 => l.c_utf8(&d.text) as u64,
                7 => l.c_base64(&d.bytes[..48 << 10], &mut bytes).1 as u64,
                8 => l.c_sieve(&mut bits, 1_000_000) as u64,
                9 => l.c_tree(&d.parents).1,
                10 => l.c_lz(&d.lz, &mut bytes).1 as u64,
                _ => {
                    let mut h = [0u64; 3];
                    unsafe {
                        (l.split)(d.csv.as_ptr(), d.csv.len() as u32, &mut h);
                        let n = (l.split_count)(&h);
                        (l.end_list_Range)(&mut h);
                        n as u64
                    }
                }
            }
        };
        let mut best = u64::MAX;
        for _ in 0..5 {
            for (_, l) in sides {
                let t = unsafe { clock_gettime_nsec_np(THREAD_CPU) };
                black_box(once(l));
                best = best.min(unsafe { clock_gettime_nsec_np(THREAD_CPU) } - t);
            }
        }
        let reps = 12_000_000u64.div_ceil(best.max(1));
        for round in 0..21usize {
            let n = sides.len();
            let mut order: Vec<usize> = (0..n).collect();
            order.rotate_left(round % n);
            if round / n % 2 == 1 { order.reverse(); }
            for (place, side) in order.into_iter().enumerate() {
                if counting {
                    let a = counters();
                    for _ in 0..reps { black_box(once(black_box(&sides[side].1))); }
                    let b = counters();
                    writeln!(file, "{name},{round},{},{},{}", sides[side].0, (b.0 - a.0) / reps, (b.1 - a.1) / reps).unwrap();
                    continue;
                }
                let wall = Instant::now();
                let t = unsafe { clock_gettime_nsec_np(THREAD_CPU) };
                for _ in 0..reps { black_box(once(black_box(&sides[side].1))); }
                let cpu = unsafe { clock_gettime_nsec_np(THREAD_CPU) } - t;
                writeln!(file, "{name},{round},{},{place},{reps},{cpu},{}", sides[side].0, wall.elapsed().as_nanos()).unwrap();
            }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "stop" => {
            let l = Lib::open(&a[2]);
            match a[3].as_str() {
                "sieve" => { l.c_sieve(&mut [0; 2], 129); }
                _ => { l.c_table(&[1, 2], &[1], &[]); }
            }
            println!("did not stop");
        }
        "check" => check(&a[2..5].iter().map(|p| Lib::open(p)).collect::<Vec<_>>()),
        _ => {
            let sides: Vec<(&str, Lib)> = a[4..].iter().map(|p| p.split_once('=').unwrap()).map(|(n, p)| (n, Lib::open(p))).collect();
            race(&a[2], &a[3], &sides)
        }
    }
}
