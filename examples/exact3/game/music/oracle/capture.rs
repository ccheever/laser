fn write_samples(name: &str, values: &[f32]) {
    let bits: Vec<_> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(name, bits).unwrap();
}

fn record_queue(name: &str, queue: &StreamQueue, values: &[f32]) {
    write_samples(name, values);
    let fields = [queue.cursor_frame(), queue.generation(), queue.underrun_frames(),
        queue.buffered_blocks() as u64, queue.credits_available() as u64,
        queue.next_block_to_fetch() as u64];
    std::fs::write(format!("{name}.state"),fields.map(|n| n.to_string()).join(" ")).unwrap();
}

fn capture_encode(samples: &[f32], meta: TrackMeta) -> Result<Vec<u8>, BlockError> {
    let blob = encode_exm1(samples, meta)?;
    let name = match samples.len() {
        6000 => "stereo", 1024 => "mono",
        8192 if meta.frames_per_bar == 1600 => "bounded",
        8192 => "gaps",
        9600 if samples[2]<0.02 => "a",
        9600 => "b",
        _ => unreachable!(),
    };
    write_samples(&format!("{name}.raw"),samples);
    std::fs::write(format!("{name}.exm1"),&blob).unwrap();
    Ok(blob)
}

fn capture_mix(s:&[f32],m:&[f32],bus:f32,master:f32,dst:&mut Vec<f32>) -> u64 {
    let clips=mix_pre_clamp(s,m,bus,master,dst);
    write_samples("sfx",s);
    write_samples("bus",m);
    write_samples("combined",dst);
    std::fs::write("clips",clips.to_string()).unwrap();
    clips
}

#[test]
fn seeded_vectors() {
    let mut seed = 199u64;
    let mut bytes = Vec::new();
    for i in 0..1024 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let t = if i == 0 {u64::MAX-1} else {seed};
        let rate=seed as u32;
        let hz=(seed>>32) as u32 | 1;
        bytes.extend(t.to_le_bytes());
        bytes.extend(rate.to_le_bytes());
        bytes.extend(hz.to_le_bytes());
        bytes.extend((u32::try_from(tick_frame_count(Tick(t),rate,hz)).unwrap()).to_le_bytes());
    }
    std::fs::write("intervals",bytes).unwrap();
}
