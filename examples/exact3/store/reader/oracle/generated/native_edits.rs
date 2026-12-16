// Native images with one rule broken at a time, for the kmutate survivors of
// round 2: logs built frame by frame (frames.lsrk, walk.lsrk: groups of
// several frames, a segment frame inside a group or of another session, a
// floor with one leg damaged, a frozen log with a group at its end, one field
// of a frame wrong under a resealed sum); parts stores with a header-only
// file or a full leaf page (parts.lsrk); slots of another version, short
// slots and roots with a commit gap; and bad selectors (native.lsrk).
// generated_native_images reads each with Rust and K and keeps it.

/// A frame laid as the original `lay` lays it, from raw header fields.
#[allow(clippy::too_many_arguments)]
fn g_lay(log: &mut Vec<u8>, at: usize, tag: &[u8; 8], ids: &[u8; 24], session: u64, origin: usize, offset: u64, data: &[u8]) -> usize {
    let mut h = tag.to_vec();
    h.extend(ids);
    h.extend(session.to_le_bytes());
    h.extend((origin as u64).to_le_bytes());
    h.extend(offset.to_le_bytes());
    h.extend((data.len() as u32).to_le_bytes());
    let sum = crc32(&[&h, data]);
    h.extend(sum.to_le_bytes());
    h.extend(data);
    let mut pos = at;
    for &byte in &h {
        if pos != at && pos.is_multiple_of(UNIT) {
            pos += 8;
        }
        if log.len() < pos + 1 {
            log.resize(pos + 1, 0);
        }
        log[pos] = byte;
        pos += 1;
    }
    pos
}

/// One frame of a group: tag, ids, view offset (u64::MAX for a host frame) and data.
#[derive(Clone)]
struct GFrame {
    tag: [u8; 8],
    ids: [u8; 24],
    offset: u64,
    data: Vec<u8>,
}

/// The frames of a group laid from `place` and again as its copy at the next
/// unit boundary; the place after the copy.
fn g_group(log: &mut Vec<u8>, session: u64, place: usize, frames: &[GFrame]) -> usize {
    let mut end = place;
    for f in frames {
        end = g_lay(log, end, &f.tag, &f.ids, session, place, f.offset, &f.data);
    }
    let mut end = end.next_multiple_of(UNIT);
    for f in frames {
        end = g_lay(log, end, &f.tag, &f.ids, session, place, f.offset, &f.data);
    }
    end.next_multiple_of(UNIT)
}

/// The host data of a segment frame for log `number` whose primary is `primary`,
/// `before` bytes past its group's origin.
fn g_host(primary: usize, before: usize, number: u32, epoch: u64, first: u64) -> Vec<u8> {
    let mut data = vec![0; HOST];
    data[0] = SEGMENT;
    data[8..16].copy_from_slice(&(primary as u64).to_le_bytes());
    data[16..24].copy_from_slice(&(before as u64).to_le_bytes());
    data[24..28].copy_from_slice(&number.to_le_bytes());
    data[32..68].copy_from_slice(&engine_unit(epoch, first)[..36]);
    data
}

/// Log 2 in file 2 from unit 1, and log 3 in file 2 at `at`, first commit 2.
fn g_log2() -> GSeg {
    GSeg { log: 2, file: 2, id: 6, frame: UNIT as u64, first: 1, epoch: 1 }
}

fn g_log3(at: usize, first: u64) -> GSeg {
    GSeg { log: 3, file: 2, id: 6, frame: at as u64, first, epoch: 1 }
}

/// The first record of a log view that begins at commit `first`.
fn g_first_record(first: u64) -> Vec<(u64, Vec<u8>)> {
    let mut view = crate::writer_tests::Log::new(1, first);
    view.relaxed(&[(b"k3".to_vec(), Some(vec![3; 9]))]);
    let range = view.records.last().unwrap().clone();
    vec![(range.start as u64, view.bytes[range].to_vec())]
}

/// A root naming `segs` (frozen, live) over `log`, its commit the one before
/// the first it names.
fn g_frames_image(log: Vec<u8>, segs: [GSeg; 2]) -> Image {
    let mut layout = vec![0u8; 96];
    layout.extend(0u32.to_le_bytes());
    let next = segs.iter().map(|s| s.log).max().unwrap_or(2) + 1;
    let commit = segs.iter().filter(|s| s.log != 0).map(|s| s.first).min().unwrap_or(1) - 1;
    let root = GSlot {
        kind: ROOT, store: STORE, generation: 1, epoch: 1, next, flags: 0,
        segs, frozen_end: 0, commit, root: 0, ends: [0, 0], durable: 0, layout,
    };
    let mut slots = root.render();
    slots.resize(SLOTS * UNIT, 0);
    let mut log = log;
    log.resize(log.len().next_multiple_of(UNIT), 0);
    Image::from([("0".into(), slots), ("l2".into(), log)])
}

/// Relaxed records of format 1 for log 2, one per commit, contiguous in the
/// view: (view offset, bytes).
fn g_records(commits: usize, seed: u8) -> Vec<(u64, Vec<u8>)> {
    let mut view = crate::writer_tests::Log::new(1, 1);
    (0..commits)
        .map(|c| {
            view.relaxed(&[(vec![b'k', seed, c as u8], Some(vec![c as u8; 3 + 20 * c]))]);
            let range = view.records.last().unwrap().clone();
            (range.start as u64, view.bytes[range].to_vec())
        })
        .collect()
}

fn g_rec(tag: &[u8; 8], (offset, data): &(u64, Vec<u8>)) -> GFrame {
    GFrame { tag: *tag, ids: ids(6), offset: *offset, data: data.clone() }
}

/// The edit applied to the second group's frame, or to the segment frames.
fn g_frame_edit(edit: u32, f: &mut GFrame) {
    match edit {
        1 => f.data[4] ^= 1,
        2 => {
            let length = u32::from_le_bytes(f.data[..4].try_into().unwrap()) + 1;
            f.data[..4].copy_from_slice(&length.to_le_bytes());
            f.data[4..8].copy_from_slice(&(!length).to_le_bytes());
        }
        3 => f.ids[20] ^= 1,
        4 => f.tag = *b"ExGroup3",
        5 => f.tag = *FLOOR,
        6 => f.data.clear(),
        7 => f.data[3] = 1,
        8 => f.data[29] = 1,
        9 => f.data[100] = 1,
        10 => f.data[8..16].copy_from_slice(&(3 * UNIT as u64).to_le_bytes()),
        11 => f.tag = *MORE,
        _ => {}
    }
}

fn g_frame_images() -> Vec<Image> {
    let mut images = Vec::new();
    let recs = g_records(6, b'f');
    // One field of a frame wrong, under a resealed sum, in both legs: the
    // second group's record frame (edits 1 to 6) or the segment frames (7 to
    // 11: reserved bytes, a primary that is not the frame's place, a MORE at
    // its own origin). Edit 12 names the first record group as the segment.
    for edit in 0..13u32 {
        let id = ids(6);
        let mut log = first_unit(&id);
        let mut seg = GFrame { tag: *FIRST, ids: id, offset: u64::MAX, data: g_host(UNIT, 0, 2, 1, 1) };
        if (7..12).contains(&edit) { g_frame_edit(edit, &mut seg); }
        g_lay(&mut log, UNIT, &seg.tag, &seg.ids, 0xA, UNIT, seg.offset, &seg.data);
        seg.data[1] = 1;
        g_lay(&mut log, 2 * UNIT, &seg.tag, &seg.ids, 0xA, UNIT, seg.offset, &seg.data);
        log.resize(5 * UNIT, 0);
        let mut place = g_group(&mut log, 0xA, 5 * UNIT, &[g_rec(FIRST, &recs[0])]);
        let mut second = g_rec(FIRST, &recs[1]);
        if edit < 7 { g_frame_edit(edit, &mut second); }
        place = g_group(&mut log, 0xA, place, &[second]);
        g_group(&mut log, 0xA, place, &[g_rec(FIRST, &recs[2])]);
        let named = if edit == 12 { GSeg { frame: 5 * UNIT as u64, ..g_log2() } } else { g_log2() };
        images.push(g_frames_image(log, [GSeg::default(), named]));
    }
    // Groups of two and three frames (a FIRST, then MOREs), and the same
    // with a FIRST where a MORE belongs and a MORE where the FIRST belongs.
    for shape in 0..4u32 {
        let id = ids(6);
        let mut log = first_unit(&id);
        let mut place = begin(&mut log, &id, 0xA);
        let mut a = vec![g_rec(FIRST, &recs[0]), g_rec(MORE, &recs[1])];
        let mut b = vec![g_rec(FIRST, &recs[2]), g_rec(MORE, &recs[3]), g_rec(MORE, &recs[4])];
        if shape == 2 { b[1].tag = *FIRST; }
        if shape == 3 { a[0].tag = *MORE; }
        place = g_group(&mut log, 0xA, place, &a);
        if shape != 1 { place = g_group(&mut log, 0xA, place, &b); }
        g_group(&mut log, 0xA, place, &[g_rec(FIRST, &recs[5])]);
        images.push(g_frames_image(log, [GSeg::default(), g_log2()]));
    }
    // A writer that moved to log 3 inside a group: the group at `p` holds a
    // record of log 2, then at the next unit boundary `b` the segment frames
    // of log 3 (MORE, naming `p`), then a record of log 3. Its copy holds the
    // record of log 2, two zero units where the segment frames stand, and the
    // record of log 3. The root names log 2 and log 3, or log 3 alone (the
    // walk then begins at `b`, inside the group); the segment frames are in
    // the group's session or another.
    // Log 2 holds commits 1 and 2 here; log 3 begins at commit 3.
    let recs3 = g_first_record(3);
    for (both, session) in [(true, 0xAu64), (false, 0xA), (true, 0xB), (false, 0xB)] {
        let id = ids(6);
        let mut log = first_unit(&id);
        let place = begin(&mut log, &id, 0xA);
        let p = g_group(&mut log, 0xA, place, &[g_rec(FIRST, &recs[0])]);
        let end = g_lay(&mut log, p, FIRST, &id, 0xA, p, recs[1].0, &recs[1].1);
        let b = end.next_multiple_of(UNIT);
        let mut host = g_host(b, b - p, 3, 1, 3);
        g_lay(&mut log, b, MORE, &id, session, p, u64::MAX, &host);
        host[1] = 1;
        g_lay(&mut log, b + UNIT, MORE, &id, session, p, u64::MAX, &host);
        let end = g_lay(&mut log, b + 2 * UNIT, MORE, &id, 0xA, p, recs3[0].0, &recs3[0].1);
        let copy = end.next_multiple_of(UNIT);
        g_lay(&mut log, copy, FIRST, &id, 0xA, p, recs[1].0, &recs[1].1);
        g_lay(&mut log, copy + (b - p) + 2 * UNIT, MORE, &id, 0xA, p, recs3[0].0, &recs3[0].1);
        let segs = if both { [g_log2(), g_log3(b, 3)] } else { [GSeg::default(), g_log3(b, 3)] };
        images.push(g_frames_image(log, segs));
    }
    // A segment frame of log 3 after log 2's groups, the root not naming it:
    // in the current session (a later segment the walk reads) or another.
    for session in [0xAu64, 0xB] {
        let id = ids(6);
        let mut log = first_unit(&id);
        let mut place = begin(&mut log, &id, 0xA);
        place = g_group(&mut log, 0xA, place, &[g_rec(FIRST, &recs[0])]);
        let at = place.next_multiple_of(UNIT);
        let p = g_segment(&mut log, &id, session, at, 3, 1, 2);
        g_group(&mut log, session, p, &[g_rec(FIRST, &g_first_record(2)[0])]);
        images.push(g_frames_image(log, [GSeg::default(), g_log2()]));
    }
    // A frozen log in its own file whose root ends it at the place of a
    // later group in that file (written after the root): the walk stops at
    // the end the root names. The live log 3 is in file 3.
    {
        let id = ids(6);
        let mut log = first_unit(&id);
        let mut place = begin(&mut log, &id, 0xA);
        place = g_group(&mut log, 0xA, place, &[g_rec(FIRST, &recs[0])]);
        let frozen_end = place;
        g_group(&mut log, 0xA, place, &[g_rec(FIRST, &recs[1])]);
        log.resize(log.len().next_multiple_of(UNIT), 0);
        let id7 = ids(7);
        let mut other = first_unit(&id7);
        let p = g_segment(&mut other, &id7, 0xB, UNIT, 3, 1, 2);
        g_group(&mut other, 0xB, p, &[g_rec(FIRST, &g_first_record(2)[0])]);
        let mut seg3 = g_log3(UNIT, 2);
        seg3.file = 3;
        seg3.id = 7;
        let mut image = g_frames_image(log, [g_log2(), seg3]);
        other.resize(other.len().next_multiple_of(UNIT), 0);
        image.insert("l3".into(), other);
        let slots = image.get_mut("0").unwrap();
        // frozen_end is the u64 after the two segments (root offset 136).
        slots[136..144].copy_from_slice(&(frozen_end as u64).to_le_bytes());
        let sum_at = UNIT - 4;
        let sum = crc32(&[&slots[..sum_at]]);
        slots[sum_at..UNIT].copy_from_slice(&sum.to_le_bytes());
        images.push(image);
    }
    // A floor after session A's group (FLOOR at its own origin, the view's
    // length, and its copy a unit later), then session B's group after it:
    // both floor frames whole, the primary damaged, or the copy damaged.
    for damaged in 0..3u32 {
        let id = ids(6);
        let mut log = first_unit(&id);
        let mut place = begin(&mut log, &id, 0xA);
        place = g_group(&mut log, 0xA, place, &[g_rec(FIRST, &recs[0])]);
        let length = recs[0].0 + recs[0].1.len() as u64;
        g_lay(&mut log, place, FLOOR, &id, 0xA, place, length, &[]);
        g_lay(&mut log, place + UNIT, FLOOR, &id, 0xA, place, length, &[]);
        if damaged > 0 {
            log[place + (damaged as usize - 1) * UNIT + 40] ^= 1;
        }
        g_group(&mut log, 0xB, place + 2 * UNIT, &[g_rec(FIRST, &recs[1])]);
        images.push(g_frames_image(log, [GSeg::default(), g_log2()]));
    }
    images
}


/// Parts stores with the fixed edits past G_PART_EDITS (g_parts_store), their
/// root alone in the slots.
fn g_part_edit_images() -> Vec<Image> {
    let mut images = Vec::new();
    for e in 35..=38u64 {
        let store = g_parts_store(&mut GRng(0x9a77 ^ e), Some(e));
        let mut slots = store.root.render();
        slots.resize(SLOTS * UNIT, 0);
        let mut image = store.files.clone();
        image.insert("0".into(), slots);
        images.push(image);
    }
    images
}

/// The selector with one field wrong: its closing sum; its magic, its u32 at
/// 48 or its store (zero) under resealed sums; its partition.
fn g_bad_selectors() -> Vec<Vec<u8>> {
    let reseal = |b: &mut Vec<u8>, header: bool| {
        if header {
            let sum = crc(&b[..12]);
            b[12..16].copy_from_slice(&sum.to_le_bytes());
        }
        let sum = crc32(&[&b[..60]]);
        b[60..64].copy_from_slice(&sum.to_le_bytes());
    };
    let mut out = Vec::new();
    for v in 0..5 {
        let mut b = selector();
        match v {
            0 => { b[63] ^= 1; out.push(b); continue; }
            1 => { b[0] ^= 1; reseal(&mut b, true); }
            2 => { b[48] = 3; reseal(&mut b, false); }
            3 => { b[32..48].fill(0); reseal(&mut b, false); }
            _ => { b[16] ^= 1; reseal(&mut b, false); }
        }
        out.push(b);
    }
    out
}

/// Rewrites the u64 at `at` of the root in slot 0 and reseals the slot.
fn g_root_u64(image: &mut Image, at: usize, v: u64) {
    let slots = image.get_mut("0").unwrap();
    slots[at..at + 8].copy_from_slice(&v.to_le_bytes());
    let sum = crc32(&[&slots[..UNIT - 4]]);
    slots[UNIT - 4..UNIT].copy_from_slice(&sum.to_le_bytes());
}

/// Slots and roots beside the logs: a head slot sealed under another format
/// version; a slots file one unit short; and roots whose commit leaves a gap
/// before the first commit of their logs.
fn g_slot_edit_images() -> Vec<Image> {
    let frames = g_frame_images();
    let mut images = Vec::new();
    let mut other = frames[0].clone();
    {
        let slots = other.get_mut("0").unwrap();
        let mut h = MAGIC.to_vec();
        h.extend([VERSION + 1, 0, HEAD, 0]);
        let sum = crc(&h);
        h.extend(sum.to_le_bytes());
        slots[3 * UNIT..3 * UNIT + 16].copy_from_slice(&h);
    }
    images.push(other);
    let mut short = frames[0].clone();
    short.get_mut("0").unwrap().truncate((SLOTS - 1) * UNIT);
    images.push(short);
    // frames[0] names log 2 from commit 1; frames[18] (log 3 alone, inside a
    // group) names log 3 from commit 3.
    for (i, commit) in [(0usize, 2u64), (18, 0), (18, 1)] {
        let mut image = frames[i].clone();
        g_root_u64(&mut image, 144, commit);
        images.push(image);
    }
    images
}
