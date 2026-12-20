//! @ref LLP 0049.017.014#frozen-counter-trial
#[path = "../packet.rs"]
mod oracle;
use std::{hint::black_box, time::Instant};

#[repr(C)]
#[derive(Copy, Clone)]
struct View {
    ptr: *mut u32,
    len: u32,
}
#[repr(C)]
struct Pair {
    value: u64,
    status: u32,
}
type Entry = unsafe extern "C" fn(View, u32, *mut u64) -> u32;
unsafe extern "C" {
    fn o2_tally(p: *mut u32, n: u32, cut: u32) -> u64;
    fn packet(p: *mut u32, n: u32, cut: u32) -> u64;
    fn packet4(p: *mut u32, n: u32, cut: u32) -> u64;
    fn astra_two_pass(p: *mut u32, n: u32, cut: u32) -> Pair;
    fn astra_grouped_pass(p: *mut u32, n: u32, cut: u32) -> Pair;
}
macro_rules! o2 {
    ($name:ident, $f:ident) => {
        unsafe extern "C" fn $name(a: View, k: u32, out: *mut u64) -> u32 {
            let v = unsafe { $f(a.ptr, a.len, k) };
            unsafe {
                out.write(match v {
                    0 => 0,
                    1 => 1 << 32,
                    i => (2 << 32) | (i - 2),
                })
            };
            0
        }
    };
}
macro_rules! astra {
    ($name:ident, $f:ident) => {
        unsafe extern "C" fn $name(a: View, k: u32, out: *mut u64) -> u32 {
            let r = unsafe { $f(a.ptr, a.len, k) };
            unsafe { out.write(r.value) };
            r.status
        }
    };
}
o2!(portable, o2_tally);
o2!(two, packet);
o2!(four, packet4);
astra!(scalar, astra_two_pass);
astra!(wide, astra_grouped_pass);

macro_rules! lineup {
    ($($f:ident),*) => {
        unsafe extern "C" { $(fn $f(a: View,k:u32,out:*mut u64)->u32;)* }
        fn entries() -> Vec<(&'static str,Entry)> {
            vec![("o2",portable),("o2two",two),("o2four",four),
                 ("astra",scalar),("grouped",wide),$((stringify!($f),$f)),*]
        }
    };
}
include!(env!("ENTRIES"));

fn invoke(f: Entry, words: &mut [u32], cut: u32) -> u64 {
    let mut out = u64::MAX;
    let a = View {
        ptr: words.as_mut_ptr(),
        len: words.len().try_into().unwrap(),
    };
    // Single exclusive live slice and a disjoint output for the synchronous call.
    assert_eq!(unsafe { f(a, cut, &mut out) }, 0);
    out
}
fn reference(data: &mut [u32], cut: u32) -> u64 {
    let Some((keys, bins)) = data.split_at_mut_checked(cut as usize) else {
        return 1 << 32;
    };
    for (pos, &k) in keys.iter().enumerate() {
        if k as usize >= bins.len() {
            return (2 << 32) | pos as u64;
        }
    }
    for &k in keys.iter() {
        bins[k as usize] = bins[k as usize].wrapping_add(1);
    }
    0
}
fn rng(s: &mut u64) -> u32 {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*s >> 32) as u32
}

#[derive(Clone)]
struct Job {
    data: Vec<u32>,
    original: Vec<u32>,
    offset: usize,
    cut: u32,
}
fn workload(case: &str) -> (Vec<Job>, usize) {
    let mut seed = 25163;
    let mut jobs = vec![];
    for t in 0..64 {
        let (n, m) = match case {
            "tiny" => ((rng(&mut seed) % 34) as usize, 7),
            "spread257" => (257, 67),
            "hot" => (4096, 1),
            "batch" => (1024, 223),
            "first" | "late" | "spread4096" => (4096, 1021),
            _ => panic!("unknown case"),
        };
        let offset = t % 4;
        let mut data = vec![0xa5a5a5a5; offset + n + m + 1];
        for i in 0..n {
            data[offset + i] = rng(&mut seed) % m as u32
        }
        for i in 0..m {
            data[offset + n + i] = u32::MAX - (rng(&mut seed) % 13)
        }
        if case == "first" {
            data[offset] = m as u32
        }
        if case == "late" || (case == "tiny" && n > 0 && t % 7 == 0) {
            data[offset + n - 1] = u32::MAX
        }
        jobs.push(Job {
            original: data.clone(),
            data,
            offset,
            cut: n as u32,
        });
    }
    let loops = match case {
        "tiny" => 384,
        "first" => 512,
        "spread257" => 32,
        "late" => 8,
        "batch" => 8,
        _ => 2,
    };
    (jobs, loops)
}

fn measured(f: Entry, name: &str, case: &str) {
    let (mut jobs, loops) = workload(case);
    let mut expected = jobs.clone();
    let mut answers = vec![];
    for job in &mut expected {
        let end = job.data.len() - 1;
        let mut answer = 0;
        for _ in 0..if case == "batch" { 1 } else { loops } {
            answer = reference(&mut job.data[job.offset..end], job.cut);
        }
        answers.push(answer);
    }
    let mut sum = 0u64;
    let batch = case == "batch";
    let start = Instant::now();
    for _ in 0..loops {
        for job in &mut jobs {
            let end = job.data.len() - 1;
            if batch {
                job.data.copy_from_slice(&job.original);
            }
            let input = &mut job.data[job.offset..end];
            sum = sum.wrapping_add(invoke(f, input, job.cut));
            if batch {
                sum = sum.wrapping_add(input.iter().map(|&x| u64::from(x)).sum::<u64>());
            }
        }
    }
    let ns = start.elapsed().as_nanos();
    let mut one = 0u64;
    for ((got, expect), answer) in jobs.iter().zip(&expected).zip(answers) {
        assert_eq!(got.data, expect.data, "{case} {name}");
        one = one.wrapping_add(answer);
        if batch {
            one = one.wrapping_add(
                expect.data[expect.offset..expect.data.len() - 1]
                    .iter()
                    .map(|&x| u64::from(x))
                    .sum::<u64>(),
            );
        }
    }
    assert_eq!(black_box(sum), one.wrapping_mul(loops as u64));
    let storage: usize = jobs.iter().map(|j| 4 * (j.data.len() - j.offset - 1)).sum();
    println!("{case},{name},{},{ns},{storage},{sum}", jobs.len() * loops);
}

fn main() {
    let arms = entries();
    let req: Vec<_> = std::env::args().skip(1).collect();
    if req.is_empty() {
        for &(name, f) in &arms {
            let n = oracle::check(|x, c| invoke(f, x, c));
            println!("{name},{n}");
            assert_eq!(n, 151403);
        }
        return;
    }
    for item in req {
        let (case, name) = item.split_once('/').unwrap();
        let key = if name == "repeat" { "tuned" } else { name };
        let f = arms.iter().find(|e| e.0 == key).unwrap().1;
        measured(f, name, case);
    }
}
