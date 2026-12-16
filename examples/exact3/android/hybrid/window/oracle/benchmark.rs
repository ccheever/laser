// This allocator belongs only to the instrumented test binary. Observe one
// call outside each timed region. Ignore the harness's other threads.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::time::Instant;
use std::fmt::Write;

thread_local! {
    static METER: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
}
struct Meter;
#[global_allocator]
static ALLOC: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = METER.try_with(|cell| {
            if let Some((calls, bytes)) = cell.get() {
                cell.set(Some((calls + 1, bytes + layout.size())));
            }
        });
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn time(out: &mut String, round: usize, workload: &str, arm: &str, count: usize,
        mut call: impl FnMut(usize) -> usize) -> usize {
    METER.with(|m| m.set(Some((0,0))));
    for i in 0..4 { black_box(call(i)); }
    let (allocs, bytes) = METER.with(|m| m.take().unwrap());
    let start = Instant::now();
    let mut sum = 0usize;
    for i in 0..count { sum += black_box(call(i)); }
    let ns = start.elapsed().as_nanos();
    if round > 0 {
        writeln!(out, "{round}\t{workload}\t{arm}\t{count}\t{ns}\t{sum}\t{allocs}\t{bytes}").unwrap();
    }
    sum
}

pub(crate) fn measure() -> String {
    let mut out = String::from("round\tworkload\tarm\tcalls\tns\tchecksum\tallocs_per_four\tbytes_per_four\n");
    let urls = ["\tHtTpS:private", "1error:/", "test-3.4+ab:path", "ß:"];
    let plan = contract::compile("component App\n  view\n    text \"window\"\n").unwrap();
    let app = AndroidApp::from_bytes(&plan.encode()).unwrap();
    let v = Viewport { width: 391., height: 845., font: 16. };
    let stock = |url| Session::new_in_app(&app, 95, true, false, url, None, v,
        SafeAreaInsets::default(), crate::FixedMeasure, || {});
    let port = |url| Session::ah_bench_window(1, &app, 95, true, false, url,
        None, None, None, v, SafeAreaInsets::default(), crate::FixedMeasure, || {}, |_| Ok(()));
    let arms = ["rust", "repeat", "owned", "loan"];
    for url in urls {
        assert_eq!(original_url_named(url), url_named(url));
        assert_eq!(stock(url).err().unwrap(), port(url).err().unwrap());
    }
    for round in 0..13 {
        let mut expected = None;
        for j in 0..4 {
            let arm = arms[(j+round)%4];
            let mut dst = [0;65];
            let sum = time(&mut out,round,"name",arm,200000,|i| {
                let url = black_box(urls[i%4]);
                match arm {
                    "loan" => {
                        let n = k::ah_window_url_named(url.as_bytes(),0,true,&mut dst).unwrap();
                        black_box(&dst[..(n-256) as usize]).len()
                    }
                    "owned" => black_box(url_named(url)).len(),
                    _ => black_box(original_url_named(url)).len(),
                }
            });
            assert_eq!(*expected.get_or_insert(sum),sum);
        }
        let mut expected = None;
        for j in 0..3 {
            let arm = arms[(j+round)%3];
            let sum = time(&mut out,round,"refused_boot",arm,400,|i| {
                let url = black_box(urls[i%4]);
                let result = if arm=="owned" { port(url) } else { stock(url) };
                black_box(result.err().unwrap()).len()
            });
            assert_eq!(*expected.get_or_insert(sum),sum);
            assert_eq!(app.app.window_count(),0);
        }
    }
    out
}
