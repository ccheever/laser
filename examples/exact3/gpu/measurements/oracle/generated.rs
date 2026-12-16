// Compile both trees in the same process, with opposite debug and overflow settings.
#[path = "adapt/admission.rs"]
mod adapt;
#[path = "stock/admission.rs"]
mod stock;
use std::panic::{UnwindSafe, catch_unwind};

fn observed<T>(f: impl FnOnce() -> T + UnwindSafe) -> Result<T, String> {
    catch_unwind(f).map_err(|p| {
        p.downcast_ref::<String>()
            .cloned()
            .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
            .expect("panic message")
    })
}
macro_rules! compare {
    ($what:expr, $arg:expr, $a:expr, $b:expr) => {{
        let (expected, actual) = (observed(|| $a), observed(|| $b));
        assert_eq!(expected, actual, "{} input {:?}", $what, $arg);
        expected.is_err() as usize
    }};
}
macro_rules! api {
    ($m:ident, $s:expr, readings) => {{
        let (rows, loads) = $m::readings($s);
        (bits(rows), loads)
    }};
    ($m:ident, $s:expr, vulkan_readings) => {{
        let (rows, loads) = $m::vulkan_readings($s);
        (bits(rows), loads)
    }};
    ($m:ident, $s:expr, launches) => {
        $m::launches($s).map(|row| {
            row.map(|item| {
                item.map(|x| (x.submission.to_bits(), x.whole.map(|a| a.map(f64::to_bits))))
            })
        })
    };
    ($m:ident, $s:expr, work) => {
        $m::work($s).map(|row| {
            row.map(|item| match item {
                $m::Work::Unread(s) => Err(s),
                $m::Work::Counted { cycles, core } => Ok((cycles, core)),
            })
        })
    };
    ($m:ident, $s:expr, findings) => {
        $m::findings($s)
    };
    ($m:ident, $s:expr, vulkan) => {{
        let x = $m::vulkan($s);
        (x.findings, x.frames, x.readings)
    }};
}
fn bits<const N: usize>(rows: [stock::Reading<N>; 3]) -> [[Option<[u64; 2]>; N]; 3] {
    rows.map(|row| row.map(|pair| pair.map(|a| a.map(f64::to_bits))))
}
fn record(s: &str, counts: &mut [(usize, usize); 6]) {
    macro_rules! check {
        ($i:expr,$name:ident) => {{
            counts[$i].1 += compare!(
                stringify!($name),
                s,
                api!(stock, s, $name),
                api!(adapt, s, $name)
            );
            counts[$i].0 += 1;
        }};
    }
    check!(0, readings);
    check!(1, vulkan_readings);
    check!(2, work);
    check!(3, launches);
    check!(4, findings);
    check!(5, vulkan);
}
macro_rules! finding {
    ($m:ident, $f:ident, $($args:expr),*) => {
        $m::$f($($args),*).into_iter().map(|x|match x {
            $m::Finding::Miss(s,x,y)=>(s,Some([x.to_bits(),y.to_bits()])),
            $m::Finding::Unread(s)=>(s,None)
        }).collect::<Vec<_>>()
    }
}
fn numbers() -> usize {
    let v = [
        -0.,
        0.,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -1.,
        1.,
        f64::MAX,
        0.85,
    ];
    let mut n = 0;
    for x in v {
        for y in v {
            for share in v {
                let pair = Some([x, y]);
                let bars = [("a\0β", share), ("other", 1.)];
                compare!(
                    "judge_by",
                    (bars, pair),
                    finding!(stock, judge_by, bars, [pair, None]),
                    finding!(adapt, judge_by, bars, [pair, None])
                );
                compare!(
                    "judge",
                    pair,
                    finding!(stock, judge, [pair; 5]),
                    finding!(adapt, judge, [pair; 5])
                );
                let pairs = [pair, Some([y, share]), Some([share, x])];
                assert_eq!(
                    stock::medians(pairs).map(|a| a.map(f64::to_bits)),
                    adapt::medians(pairs).map(|a| a.map(f64::to_bits)),
                    "{pairs:?}"
                );
                n += 1;
            }
        }
    }
    for a in [
        0,
        1,
        2,
        1 << 64,
        u128::MAX / 100,
        u128::MAX / 100 + 1,
        u128::MAX,
    ] {
        for b in [0, 1, u128::MAX / 85, u128::MAX / 85 + 1, u128::MAX] {
            let cycles = [a, b];
            let core = usize::MAX;
            let l = stock::Work::Counted { cycles, core };
            let r = adapt::Work::Counted { cycles, core };
            compare!("met", cycles, l.met(), r.met());
            compare!("said", cycles, l.said("α", "β"), r.said("α", "β"));
            assert_eq!(l.medians(), r.medians());
            let (x, y) = (l.ratio().unwrap(), r.ratio().unwrap());
            assert!(
                x.to_bits() == y.to_bits() || x.is_nan() && y.is_nan(),
                "{cycles:?} {x} {y}"
            );
        }
    }
    n
}
fn main() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if p.location().unwrap().file().ends_with("generated.rs") {
            hook(p)
        }
    }));
    let target = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut counts = [(0, 0); 6];
    let mut seed = 0xfecd3a71bu64;
    let mut invalid = 0;
    let mut good = 0;
    for i in 0..target {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = seed >> 32;
        let p = x % 3 + 1;
        let mode = ["cold", "warm", "wgpu"][(seed % 3) as usize];
        let gap = ["\t", " ", "\u{2003}", "\u{b}", "\r", "\u{a0}"][x as usize % 6];
        let name = ["heavy", "steady"][x as usize % 2];
        let value = [
            "-0.0", "+inf", "-Inf", "NaN", "5e-324", "", "1e9999", "0.0001", "1.2.3", "1e-",
            "1e20", "1", "41", "-4", "1e-5", "1e16",
        ][(x % 16) as usize];
        let s = match i % 64 {
            0 => format!("launch {p} {mode} - - {value}"),
            1 => format!("launch {p} {mode} 1,{value} - {x}"),
            2 => format!(
                "launch {} cold - - 0",
                [
                    "0",
                    "4",
                    "4294967295",
                    "4294967296",
                    "18446744073709551616",
                    "-1",
                    "x",
                    "+"
                ][(x % 8) as usize]
            ),
            3 => format!("launch {p} {mode} - - {x}\nlaunch {p} {mode} - - {x}"),
            4 => format!(
                "frame {p} {name} 0,0,0 40,0,0 1,0,2 2,0,2 3,1,3 2,2,2 4,1,5 3,2,4 {value},0,3"
            ),
            5 => format!("launch {p} cold - - 0 0 0\r\nlaunch {p} wgpu - - {x} {x} 0"),
            6 => format!("launch {p} μ{value}\0 - - 2"),
            7 => format!("launch {p} wgpu - - 2 {value} 1"),
            8..=11 => format!(
                "frame {p} {name} 40,0,0 1,1,1 1,0,2 2,1,2 1,0,1 0,0,0 4,0,4 1,1,1 0,0,0\n# complete\t{p}"
            ),
            12..=19 => format!("launch{gap}{p}{gap}{mode} - - {x}.25 {seed} 0\r\n# complete\t{p}"),
            20..=27 => {
                format!("launch {p} cold - - {x}\nlaunch {p} wgpu - - 11\nlaunch {p} warm - - 5")
            }
            28..=35 => format!(
                "# counters\t{p}\tcycles none: {x}\tinstructions opened\tperf_event_paranoid -1\n# complete\t{p}"
            ),
            36..=43 => format!(
                "held\t{p}\t{name}\tnot read: {x}\r\n# block\t{p}\t{name}\theld\twgpu\t{x}\t-"
            ),
            44..=51 => format!(
                "counted\t{p}\t{name}\theld\tvulkan {x}.5,0,{seed}\twgpu 3,2,4\tblocks 24\tframes 100"
            ),
            52..=59 => format!("# cores\t{p}\t{x},0,1\n# complete\t{p}\n# {value}"),
            _ => format!("# {x}{}\r\n\n", char::from((x % 32) as u8)),
        };
        record(&s, &mut counts);
        let mut raw = s.into_bytes();
        let j = (seed as usize) % raw.len();
        raw[j] = (i / 64) as u8;
        let valid = std::str::from_utf8(&raw).is_ok();
        let code = adapt::utf8(&raw);
        assert_eq!(valid, code, "{raw:?}");
        if valid { good += 1 } else { invalid += 1 }
    }
    // Force the incremental path on every harvested record. The CRLF
    // straddles the first page without changing any original row.
    let input = std::fs::read(std::env::var_os("GM_STREAM_RECORDS").unwrap()).unwrap();
    let mut rest = &input[..];
    let mut streamed = [(0, 0); 6];
    let prefix = format!("#{}\r\n", "x".repeat(65534));
    while !rest.is_empty() {
        let n = usize::try_from(u64::from_le_bytes(rest[..8].try_into().unwrap())).unwrap();
        let original = std::str::from_utf8(&rest[8..8 + n]).unwrap();
        record(&format!("{prefix}{original}"), &mut streamed);
        rest = &rest[8 + n..];
    }
    println!("streamed {} {}", streamed[0].0, streamed[0].1);
    let mut rows = 0;
    for line in [
        "# complete\t1\nX",
        "held\t1\theavy\tnot read: a\nb",
        "# complete\t1\r",
        "counted\t2\tsteady\tβ\0x",
        "not a row",
    ] {
        let mut l = stock::frame_bar::Evidence::default();
        let mut r = adapt::frame_bar::Evidence::default();
        assert_eq!(l.row(line), r.row(line), "{line:?}");
        for p in 0..3 {
            for w in 0..2 {
                assert_eq!(
                    format!("{:?}", l.work(p, w)),
                    format!("{:?}", r.work(p, w)),
                    "{line:?}"
                );
            }
        }
        rows += 1;
    }
    println!("row_boundaries {rows} 0");
    for line in [
        "launch 1 cold - - 1 0 0",
        "launch 4 cold - - 0 0 0.0000005",
        "launch 4 cold - - 0 0 0.0000005000000000000001",
        "launch 1 cold - - 0 0 0.0000005",
        "launch 2 cold - - 0.25 0.5000005 0.25",
        "launch 1 cold - - 0 0 0.0000004999999999999999",
        "launch 1 cold - - 0 0 0.0000005000000000000001",
        "launch 1 cold - - 1.7976931348623157e308",
        "launch 1 cold - - 1.7976931348623158e308",
        "launch 1 cold - - 1.7976931348623159e308",
        "launch 1 cold +inf,0,0 - 1",
        "launch 1 cold 1.7976931348623158e308,0,0 - 1",
    ] {
        record(line, &mut counts);
    }
    for s in [
        format!("{}# counters\t2\tbad\n# complete\t2", "\n".repeat(65532)),
        format!(
            "{}# ignored {}\nlaunch 2 cold - - 1",
            "\n".repeat(65533),
            "β".repeat(100000)
        ),
        format!("launch 1 cold - - {}1", "0".repeat(65536)),
        format!("launch 1 {} - - 1", "β".repeat(8192)),
        format!("x 1 z {}1 0", "0.000001,".repeat(1024)),
        format!("# {}\nlaunch 1 cold - - 1", "x".repeat(1 << 20)),
    ] {
        record(&s, &mut counts)
    }
    for (name, (n, bad)) in [
        "readings",
        "vulkan_readings",
        "work",
        "launches",
        "findings",
        "vulkan",
    ]
    .into_iter()
    .zip(counts)
    {
        println!("{name} {n} {bad}")
    }
    println!("utf8 {} {invalid}", good + invalid);
    println!("float_triples {} 0", numbers());
}
