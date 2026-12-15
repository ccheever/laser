// The pinned page exports below see a recording room. The integrated
// test runs them again against the real simulation and producer.
mod room {
    use exact_gpu_device::Frame;
    #[derive(Default)]
    pub struct Args {
        pub lamps: u32,
        pub moving: u32,
    }
    pub fn solids() {}
    pub fn prepare(a: Args, _: ()) -> ((), (), Vec<u32>) {
        ((), (), vec![a.lamps, a.moving])
    }
    thread_local! {pub static LOG: std::cell::RefCell<Vec<u32>>=const { std::cell::RefCell::new(vec![]) };}
    pub fn draw(_: &(), _: &(), r: &mut Vec<u32>, phase: f32, first: bool) -> Frame {
        let n = (r.len() as u32 * 37 + phase.to_bits() % 47) % 311;
        LOG.with_borrow_mut(|out| out.extend([r[0], r[1], phase.to_bits(), first as u32, n]));
        r.push(n);
        Frame {
            commands: vec![],
            bytes: vec![0; n as usize],
        }
    }
    pub fn frames() -> Vec<Frame> {
        vec![
            Frame {
                commands: vec![],
                bytes: vec![],
            },
            Frame {
                commands: vec![],
                bytes: vec![0, 128, 255, 9, 7],
            },
        ]
    }
}
include!("original_page.rs");
fn main() {
    let mut rows = vec![];
    for (lights, moving, loops) in [
        (0, 0, 0),
        (16, 0, 2),
        (4, 4, 1),
        (128, 8, 103),
        (256, u32::MAX, 201),
    ] {
        let n = cluster_cpu(lights, moving, loops);
        rows.extend([lights, moving, loops, n]);
        room::LOG.with_borrow_mut(|v| rows.append(v));
    }
    std::fs::write(
        "readings.bin",
        rows.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    std::fs::write("framing.bin", lit3d_frames()).unwrap();
}
