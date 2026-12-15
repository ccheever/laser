// Separate driver for release timing. Use the shipping fixture modules
// unchanged, without the observer in the timed mixed implementation.
#![allow(dead_code, unexpected_cfgs)]
mod lantern_frames;
mod particle_measure;

#[test]
fn warm_frames() {
    use exact_gpu_device::{Handle, PresentTarget};
    let workload = std::env::var("FRAME_CASE").unwrap();
    let repeats = 10_000;
    let mut frames = vec![];
    let start;
    let elapsed;
    match workload.as_str() {
        "lantern50" | "lantern80" => {
            let mut state = lantern_frames::prepare(if workload == "lantern50" { 50 } else { 80 });
            let frame = |(r, s, v): &mut lantern_frames::Reading| {
                r.frame(s, v, 1.0, PresentTarget::SharedTexture(Handle::new(0, 1)))
            };
            frames.push(frame(&mut state));
            start = std::time::Instant::now();
            lantern_frames::measure(&mut state, repeats);
            elapsed = start.elapsed();
            frames.push(frame(&mut state));
        }
        "empty" | "full" => {
            let slots = if workload == "empty" { 0 } else { 16_384 };
            let (mut r, s, v) = particle_measure::prepared(slots);
            frames.push(particle_measure::frame(&mut r, &s, &v));
            std::hint::black_box(particle_measure::frame(&mut r, &s, &v));
            start = std::time::Instant::now();
            for _ in 0..repeats {
                std::hint::black_box(particle_measure::frame(&mut r, &s, &v));
            }
            elapsed = start.elapsed();
            frames.push(particle_measure::frame(&mut r, &s, &v));
        }
        _ => unreachable!(),
    }
    let mut packet = vec![];
    for frame in frames {
        let bytes = exact_gpu_device::encode(&frame);
        packet.extend_from_slice(&u64::try_from(bytes.len()).unwrap().to_le_bytes());
        packet.extend_from_slice(&bytes);
    }
    std::fs::write(std::env::var_os("FRAME_PACKET").unwrap(), packet).unwrap();
    println!("reading {repeats} {}", elapsed.as_nanos());
}
