use std::io::{BufWriter, Write};
use std::sync::Mutex;
use std::fs::File;
use exact_num as pin;

#[path = "tests.rs"]
mod tests;

static CASES: Mutex<Option<BufWriter<File>>> = Mutex::new(None);
static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn case(kind: u32, param: u32, a: u64, b: u64, s: &str) {
    assert!(k::num_case(kind, param, a, b, s.as_bytes()).unwrap(), "kind {kind} param {param} {a:x} {b:x} {s:?}");
    COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut lock = CASES.lock().unwrap();
    let w = lock.as_mut().unwrap();
    w.write_all(&kind.to_le_bytes()).unwrap();
    w.write_all(&param.to_le_bytes()).unwrap();
    w.write_all(&a.to_le_bytes()).unwrap();
    w.write_all(&b.to_le_bytes()).unwrap();
    w.write_all(&(s.len() as u32).to_le_bytes()).unwrap();
    w.write_all(s.as_bytes()).unwrap();
}

fn parse_case(s: &str) {
    let wide = pin::parse_f64(s);
    let narrow = pin::parse_f32(s);
    assert_eq!(wide.is_ok(), narrow.is_ok());
    let status = if s.is_empty() {1} else if wide.is_err() {2} else {0};
    case(0, status, wide.unwrap_or_default().to_bits(), narrow.unwrap_or_default().to_bits() as u64, s);
    if status != 0 {
        let err = pin::parse_f32(s).unwrap_err();
        for (style, expected) in [err.to_string(),format!("{err:?}")].into_iter().enumerate() {
            let mut dst = [0;64];
            let w=k::num_error(&mut dst,status,style as u32,0,u32::MAX,0,32).unwrap();
            assert_eq!(w.status,0);
            assert_eq!(&dst[..w.end as usize],expected.as_bytes());
        }
    }
}

fn css(s: &str) {
    assert_eq!(k::num_is_css_number(s.as_bytes()).unwrap(), pin::is_css_number(s), "{s:?}");
    for (v, expect) in [
        (k::num_css_f64(s.as_bytes()).unwrap(),pin::css_f64(s).map(f64::to_bits)),
        (k::num_css_f32(s.as_bytes()).unwrap(),pin::css_f32(s).map(|x|x.to_bits() as u64)),
        (k::num_css_percent(s.as_bytes()).unwrap(),pin::css_percent(s).map(f64::to_bits)),
    ] {
        assert_eq!((v.status,v.bits),expect.map_or((2,0),|bits|(0,bits)), "{s:?}");
    }
}

fn main() {
    *CASES.lock().unwrap() = Some(BufWriter::new(File::create("cases.bin").unwrap()));
    let mut seed = 0x355122817u64;
    let alphabet = b"09.8eE+-x1 ";
    for i in 0..10000 {
        let mut s = String::new();
        for _ in 0..i % 16 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            s.push(alphabet[(seed >> 32) as usize % alphabet.len()] as char);
        }
        css(&s);
        css(&format!("{s}%"));
        for f in [f32::from_bits(seed as u32), (seed as i32) as f32/100.] {
            let p=k::num_roundtrip_basis_points(f.to_bits()).unwrap();
            assert_eq!(p.present.then_some(p.value),pin::roundtrip_basis_points(f));
        }
    }
    for s in ["", "x"] {
        let err=pin::parse_f64(s).unwrap_err();
        for (style, expected) in [(0,format!("{err:>30}")),(1,format!("{err:?}")),(2,format!("{err:#?}"))] {
            let mut dst = [0;64];
            let w=k::num_error(&mut dst,if s.is_empty(){1}else{2},style,30,u32::MAX,1,32).unwrap();
            assert_eq!(&dst[..w.end as usize],expected.as_bytes());
        }
    }
    println!("20000 CSS tuples and 20000 basis points passed");
    for day in (-800000..=1000).chain([i64::MAX,i64::MIN, i64::MAX-719468, i64::MAX-719467]) {
        let got=k::num_civil(day).unwrap();
        assert_eq!((got.year,got.month,got.day),pin::date::civil(day));
    }
    let mut buf=[0;12];
    for (names,writer) in [(&pin::date::MONTHS[..],k::num_month as fn(&mut[u8],u32)->Result<k::NumWrite,k::LaserError>),(&pin::date::WEEKDAYS[..],k::num_weekday)] {
        for (i,name) in names.iter().enumerate() {
            let w=writer(&mut buf,i as u32).unwrap();
            assert_eq!(&buf[..w.end as usize],name.as_bytes());
        }
        assert_eq!(writer(&mut buf,names.len() as u32).unwrap().status,2);
    }
    println!("801005 civil dates and 19 names passed");
    tests::run();
    CASES.lock().unwrap().take().unwrap().flush().unwrap();
    println!("{} K oracle records passed",COUNT.load(std::sync::atomic::Ordering::Relaxed));
}
