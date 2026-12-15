#[cfg(test)]
pub(crate) fn collect(raw: &wgpu::Device, q: &wgpu::Queue) {
    let target = raw.create_buffer(&wgpu::BufferDescriptor {
        size: 8,
        usage: wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
        label: None,
    });
    let mut b = UploadBelt::new();
    println!("VECTOR wg_chunk_size()=={RUN}");
    for staged in [0, 1, RUN - 4, RUN - 1, RUN, RUN + 4, 2 * RUN - 4] {
        for n in [1, 4, 5, 16, 65536, RUN, RUN + 1] {
            b.ops.clear();
            b.staged.resize(staged, 0);
            b.write(q, 9, &target, 12, &vec![42; n]);
            let (chunk, used, target_id, offset, take) = b.ops[0];
            assert_eq!(
                (chunk, used, target_id, offset),
                (staged / RUN, (staged % RUN) as u64, 9, 12)
            );
            println!("VECTOR wg_take(staged: {staged}, remaining: {n})=={take}");
        }
    }
    for keep in [true, false] {
        for flight in 0..=5 {
            let mut b = UploadBelt::new();
            b.stats.keep_all = keep;
            b.in_flight = flight;
            b.write(q, 0, &target, 0, &[0; 4]);
            b.flush(raw, q, &BTreeMap::from([(0, target.clone())]));
            println!(
                "VECTOR wg_retain(free: 0, flight: {flight}, keep: {keep})=={}",
                b.in_flight > flight
            );
        }
        for delta in [0, 1] {
            let mut b = UploadBelt::new();
            b.stats.keep_all = keep;
            b.staged = Vec::with_capacity(MAX_STAGED_CAPACITY + delta);
            b.ops = Vec::with_capacity(MAX_OPS_CAPACITY + delta);
            b.free = Vec::with_capacity(2 * MAX_FREE_CHUNKS + delta);
            b.write(q, 0, &target, 0, &[0; 4]);
            let (s, o, f) = (b.staged.capacity(), b.ops.capacity(), b.free.capacity());
            b.flush(raw, q, &BTreeMap::from([(0, target.clone())]));
            if !keep && delta == 1 {
                println!("POOL {}", b.free.capacity());
            }
            let action = u32::from(b.staged.capacity() == 0)
                + 2 * u32::from(b.ops.capacity() == 0)
                + 4 * u32::from(b.free.capacity() < f);
            println!("VECTOR wg_trim(staged: {s}, ops: {o}, free: {f}, keep: {keep})=={action}");
        }
    }
}
#[cfg(test)]
pub(crate) fn set_flight(b: &mut UploadBelt, active: bool) {
    b.in_flight = active as usize;
}
