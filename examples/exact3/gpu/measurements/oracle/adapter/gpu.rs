#![allow(dead_code)]
use exact_gpu_device::*;
use std::time::{Duration, Instant};
mod k {
    include!(env!("GF_ABI"));
}
use k::*;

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
    assert!(gm_spread(&mut v, &mut r).unwrap());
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
        assert!(job.action < 10, "{r:?}");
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
                let delta = if job.mode == 0 { cpu() - t } else { 0 };
                let elapsed = || started.unwrap().elapsed().as_nanos() as u64;
                let block_wall = if job.mode == 0 { elapsed() } else { 0 };
                replies(&mut job, batch, &mut pixels);
                job = gm_polled(
                    &job,
                    delta,
                    if job.mode == 0 { block_wall } else { elapsed() },
                )
                .unwrap();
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
            19 if job.mode == 1 => panic!("queue did not drain"),
            code => panic!("measurement refused {code}"),
        }
    }
}
pub fn timed(
    d: &mut dyn Device,
    f: &Frame,
    n: u64,
    serial: &mut u64,
    cpu: fn() -> u64,
) -> [f64; 3] {
    let (job, _) = drive(d, f, gm_block(*serial, n).unwrap(), serial, cpu);
    [0, 1, 2].map(|i| gm_average(&job, i).unwrap())
}
pub fn first(d: &mut impl Device, f: &Frame) -> Duration {
    Duration::from_nanos(drive(d, f, gm_first().unwrap(), &mut 0, || 0).0.wall)
}
pub fn drain(d: &mut dyn Device, serial: &mut u64) {
    let mut dbytes = [0; 52];
    let j = gm_drain(*serial, &mut dbytes).unwrap();
    drive(d, &decode(&dbytes).unwrap(), j, serial, || 0);
}
pub fn run(d: &mut impl Device, id: SubmissionId, f: &Frame) -> Vec<u8> {
    let tags: Vec<_> = f
        .commands
        .iter()
        .map(|c| match c {
            Command::ReadTexture { .. } => 24,
            _ => 0,
        })
        .collect();
    drive(d, f, gm_run(id.0, &tags).unwrap(), &mut 0, || 0).1
}
pub fn check(d: &mut impl Device, wire: &[u8]) {
    let mut storage = vec![0; 1024];
    let j = loop {
        let j = gm_decode_quad(wire, &mut storage).unwrap();
        if j.action != 110 {
            break j;
        }
        storage.resize(storage.len() * 2, 0);
    };
    assert_eq!(j.action, 1);
    let pixels = drive(d, &decode(wire).unwrap(), j, &mut 0, || 0).1;
    assert_eq!(gm_check(&pixels).unwrap(), 0);
}
