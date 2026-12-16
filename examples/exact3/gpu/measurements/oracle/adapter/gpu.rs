#![allow(dead_code)]
use exact_gpu_device::*;
use std::time::{Duration, Instant};
mod k {
    include!(env!("GF_ABI"));
}
use k::*;

const WINDOW: usize = 4096;
fn frame(make: impl Fn(&mut [u8]) -> Result<u32, LaserError>) -> Frame {
    let mut d = vec![0; 128];
    loop {
        let n = make(&mut d).unwrap() as usize;
        if n <= d.len() {
            return decode(&d[..n]).unwrap();
        }
        d.resize(n, 0);
    }
}
pub fn canvas(i: u32, w: u32, h: u32) -> Frame {
    frame(|d| gm_canvas(i, w, h, d))
}
pub fn read(i: u32) -> Frame {
    frame(|d| gm_read(i, d))
}
pub fn pipelines(nonce: u64) -> Frame {
    frame(|d| gm_pipelines(nonce, d))
}
pub fn quad_frame() -> Frame {
    frame(gm_quad_frame)
}
pub fn spread(values: impl Iterator<Item = f64>) -> [f64; 3] {
    let mut v: Vec<_> = values.map(f64::to_bits).collect();
    let mut r = [0; 3];
    if v.len() > WINDOW {
        let mut state = [0; 519];
        gm_select_start(v.len() as u64, &mut state).unwrap();
        loop {
            let mut pages = v.chunks(WINDOW).peekable();
            while let Some(page) = pages.next() {
                match gm_select_page(page, pages.peek().is_none(), &mut state, &mut r).unwrap() {
                    0 => (),
                    1 => return r.map(f64::from_bits),
                    _ => unreachable!(),
                }
            }
        }
    }
    if !gm_spread(&mut v, &mut r).unwrap() {
        panic!("index out of bounds: the len is 0 but the index is 0")
    }
    r.map(f64::from_bits)
}
fn replies(job: &mut GmSession, batch: Vec<Reply>, pixels: &mut Vec<u8>) {
    for r in batch {
        let (tag, index, generation) = match &r.body {
            ReplyBody::Committed => (0, 0, 0),
            ReplyBody::Fault { .. } => (1, 0, 0),
            ReplyBody::Readback { .. } => (2, 0, 0),
            ReplyBody::PipelineReady(h) => (3, h.index, h.generation),
            ReplyBody::PassTime { .. } => (4, 0, 0),
            ReplyBody::DeviceLost { .. } => (5, 0, 0),
            ReplyBody::Refused(_) => (6, 0, 0),
            ReplyBody::PresentSkipped { .. } => (7, 0, 0),
            ReplyBody::Presentation(_) => (8, 0, 0),
            ReplyBody::BufferReadback { .. } => (9, 0, 0),
        };
        let token = job.pixels.wrapping_add(1);
        *job = gm_reply(job, r.submission.0, tag, index, generation, token).unwrap();
        match job.action {
            2 => (),
            12 if job.mode != 3 => panic!("{r:?}"),
            12 | 17 => panic!("{:?}", r.body),
            13 => panic!(
                "assertion `left == right` failed\n  left: {:?}\n right: {:?}",
                r.submission,
                SubmissionId(job.id)
            ),
            14 => panic!("assertion failed: h.index < 24 && ready.insert(h.index)"),
            15 => panic!("unexpected reply {r:?}"),
            16 => panic!("attempt to subtract with overflow"),
            21 => panic!("assertion `left == right` failed\n  left: {generation}\n right: 1"),
            22 => panic!("assertion failed: !std::mem::replace(&mut committed, true)"),
            code => panic!("unexpected reply action {code}"),
        }
        if job.pixels == token {
            if let ReplyBody::Readback { bytes, .. } = r.body {
                *pixels = bytes
            }
        }
    }
}
fn drive(
    d: &mut dyn Device,
    f: &Frame,
    mut job: GmSession,
    serial: &mut u64,
    cpu: fn() -> u64,
) -> (GmSession, Vec<u8>) {
    let mut pixels = vec![];
    let mut started = None;
    let mut t = 0;
    loop {
        match job.action {
            1 => {
                *serial = job.id;
                if job.mode == 0 || job.mode == 2 {
                    started = Some(Instant::now());
                }
                if job.mode == 0 {
                    t = cpu();
                }
                d.submit(SubmissionId(job.id), f);
                if job.mode == 1 || job.mode == 3 {
                    started = Some(Instant::now());
                }
                job = gm_requested(&job).unwrap();
            }
            2 => {
                let batch = d.poll();
                let finish = if job.mode == 0 { cpu() } else { 0 };
                let elapsed = || started.unwrap().elapsed().as_nanos() as u64;
                if job.mode == 0 {
                    job = gm_clock(&job, t, finish, elapsed()).unwrap();
                    if job.action >= 10 {
                        continue;
                    }
                }
                replies(&mut job, batch, &mut pixels);
                job = gm_polled(&job, 0, if job.mode == 0 { 0 } else { elapsed() }).unwrap();
            }
            3 => {
                std::thread::yield_now();
                job = gm_yielded(&job).unwrap();
            }
            4 => {
                std::thread::sleep(Duration::from_micros(100));
                job = gm_requested(&job).unwrap();
            }
            5 => return (job, pixels),
            10 => panic!("attempt to add with overflow"),
            20 => panic!("attempt to subtract with overflow"),
            18 => panic!(
                "assertion failed: replies.iter().any(|r|\n        r.submission == id && matches!(r.body, ReplyBody::Committed))"
            ),
            19 if job.mode == 1 => panic!("queue did not drain"),
            19 if job.mode == 2 => {
                panic!("assertion failed: start.elapsed() < Duration::from_secs(60)")
            }
            19 => panic!("assertion failed: Instant::now() < deadline"),
            code => panic!("measurement refused {code}"),
        }
    }
}
pub(super) fn timed(
    d: &mut dyn Device,
    f: &Frame,
    n: u64,
    serial: &mut u64,
    cpu: fn() -> u64,
) -> [f64; 3] {
    let (job, _) = drive(
        d,
        f,
        gm_block_policy(*serial, n, cfg!(gm_checked)).unwrap(),
        serial,
        cpu,
    );
    [0, 1, 2].map(|i| gm_average(&job, i).unwrap())
}
pub fn first(d: &mut impl Device, f: &Frame) -> Duration {
    Duration::from_nanos(drive(d, f, gm_first().unwrap(), &mut 0, || 0).0.wall)
}
pub fn drain(d: &mut dyn Device, serial: &mut u64) {
    let mut dbytes = [0; 52];
    let j = gm_drain_policy(*serial, cfg!(gm_checked), &mut dbytes).unwrap();
    if j.action == 10 {
        panic!("attempt to add with overflow")
    }
    drive(d, &decode(&dbytes).unwrap(), j, serial, || 0);
}
pub fn run(d: &mut impl Device, id: SubmissionId, f: &Frame) -> Vec<u8> {
    let mut job = gm_run(id.0, &[]).unwrap();
    for page in f.commands.chunks(WINDOW) {
        let tags: Vec<_> = page
            .iter()
            .map(|c| match c {
                Command::ReadTexture { .. } => 24,
                _ => 0,
            })
            .collect();
        job = gm_more(&job, &tags).unwrap();
    }
    job.checked = cfg!(gm_checked);
    drive(d, f, job, &mut 0, || 0).1
}
pub fn check(d: &mut impl Device, wire: &[u8]) {
    let mut state = [0; 112];
    gm_wire_start(wire.len() as u64, &mut state).unwrap();
    for page in wire.chunks(WINDOW) {
        gm_wire_page(page, &mut state).unwrap();
    }
    let j = gm_wire_finish(&state, cfg!(gm_checked)).unwrap();
    if j.action != 1 {
        let mut message = [0; 128];
        let n = gm_wire_reason(j.action, &mut message).unwrap() as usize;
        let reason = std::str::from_utf8(&message[..n]).unwrap();
        panic!("called `Result::unwrap()` on an `Err` value: DecodeError({reason:?})");
    }
    let pixels = drive(d, &decode(wire).unwrap(), j, &mut 0, || 0).1;
    // Any buffer larger than a loan must also fail the exact size check.
    let loan = if u32::try_from(pixels.len()).is_ok() {
        &pixels[..]
    } else {
        &[]
    };
    let result = gm_pixel_result(loan).unwrap();
    let (actual, expected) = match result & 0xffff_ffff {
        0 => return,
        1 => (pixels.len() as u64, 262144),
        2 => (result >> 32, 52736),
        3 => (result >> 32, 9600),
        4 => (result >> 32, 3200),
        _ => unreachable!(),
    };
    panic!("assertion `left == right` failed\n  left: {actual}\n right: {expected}");
}
