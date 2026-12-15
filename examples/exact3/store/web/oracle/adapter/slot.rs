fn slot_fields(s: Slot) -> [u64; 25] {
    [
        s.store as u64,
        (s.store >> 64) as u64,
        s.generation,
        s.epoch,
        s.next.into(),
        s.flags.into(),
        s.logs[0].into(),
        s.files[0].into(),
        s.ids[0],
        s.frames[0],
        s.firsts[0],
        s.epochs[0],
        s.logs[1].into(),
        s.files[1].into(),
        s.ids[1],
        s.frames[1],
        s.firsts[1],
        s.epochs[1],
        s.end,
        s.commit,
        s.root,
        s.ends[0],
        s.ends[1],
        s.durable,
        s.synced as u64,
    ]
}

fn as_slot(s: &[u64]) -> Slot {
    Slot {
        store: k::join(s[0], s[1]),
        generation: s[2],
        epoch: s[3],
        next: s[4] as u32,
        flags: s[5] as u32,
        logs: [s[6] as u32, s[12] as u32],
        files: [s[7] as u32, s[13] as u32],
        ids: [s[8], s[14]],
        frames: [s[9], s[15]],
        firsts: [s[10], s[16]],
        epochs: [s[11], s[17]],
        end: s[18],
        commit: s[19],
        root: s[20],
        ends: [s[21], s[22]],
        durable: s[23],
        synced: s[24] != 0,
    }
}

fn layout_loan(l: &runs::Layout) -> Vec<u64> {
    let mut f = vec![0; 27];
    f[0] = l.store as u64;
    f[1] = (l.store >> 64) as u64;
    f[2] = l.commit;
    f[3] = l.tables.len() as u64;
    if let Some(r) = l.list.root {
        f[4..7].copy_from_slice(&[r.file.into(), r.offset, r.checksum.into()]);
    }
    f[7] = l.list.count.into();
    f[8] = l.files.len() as u64;
    for (r, chunk) in l.tables.iter().zip(f[9..].chunks_exact_mut(3)) {
        chunk.copy_from_slice(&[r.file.into(), r.offset, r.checksum.into()]);
    }
    for file in &l.files {
        f.extend([
            file.number.into(),
            file.id,
            file.end,
            file.referenced,
            file.values as u64,
        ]);
    }
    f
}

fn decode_layout(b: &[u8], head: bool) -> Option<runs::Layout> {
    let mut f = [0; 707];
    if !k::sw_read_layout(b, head, &mut f).unwrap() {
        return None;
    }
    let reference = |n: usize| parts::table::Ref {
        file: f[n] as u32,
        offset: f[n + 1],
        checksum: f[n + 2] as u32,
    };
    Some(runs::Layout {
        store: k::join(f[0], f[1]),
        commit: f[2],
        tables: (0..f[3] as usize).map(|i| reference(9 + 3 * i)).collect(),
        list: runs::list::Tree {
            root: (f[4] != 0).then(|| reference(4)),
            count: f[7] as u32,
            levels: Vec::new(),
        },
        files: f[27..]
            .chunks_exact(5)
            .take(f[8] as usize)
            .map(|row| runs::RunFile {
                number: row[0] as u32,
                id: row[1],
                end: row[2],
                referenced: row[3],
                values: row[4] != 0,
            })
            .collect(),
    })
}

fn decode_slots(b: &[u8], store: u128, rule: Heads) -> Result<Slots, Refusal> {
    let mut f = [0; 182];
    k::outcome(
        k::sw_read_slots_by(b, store as u64, (store >> 64) as u64, rule as u32, &mut f).unwrap(),
    )?;
    let slot = |i: usize| (f[6] & (1 << i) != 0).then(|| as_slot(&f[7 + i * 25..]));
    let index = |i: usize| (f[i] != u32::MAX as u64).then_some(f[i] as usize);
    let at = f[0] as usize;
    Ok(Slots {
        root: slot(at).unwrap(),
        layout: decode_layout(&b[at * UNIT..(at + 1) * UNIT], false).unwrap(),
        roots: std::array::from_fn(slot),
        heads: std::array::from_fn(|i| slot(i + 3)),
        view: HeadView {
            durable: index(2),
            class: index(3).zip(index(4)),
        },
        anchor: f[1] as usize,
    })
}

fn meter(event: u32, bytes: &[u8]) {
    #[cfg(any(test, feature = "observe"))]
    CRC32_BYTES.with(|c| {
        let mut m = [c.get()];
        assert!(k::sw_crc_work(event, bytes, &mut m).unwrap());
        c.set(m[0]);
    });
    #[cfg(not(any(test, feature = "observe")))]
    let _ = (event, bytes);
}
