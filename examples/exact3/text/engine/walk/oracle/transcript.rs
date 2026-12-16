#[cfg(test)]
std::thread_local! {
    static REPLIES:std::cell::RefCell<Vec<u32>>=Default::default();
}

#[cfg(test)]
fn record_reply(j: &k::TeWalkJob, r: &k::TeWalkReply, line: k::TeLineRange) {
    REPLIES.with_borrow_mut(|data| {
        let signature = [
            j.start,
            j.index,
            j.cell,
            j.byte,
            j.kind,
            j.soft,
            j.fit,
            j.measure,
            j.run,
            j.first_byte,
            j.last_byte,
            j.continuation,
            j.previous,
            j.run_hint,
            j.hint,
        ]
        .into_iter()
        .fold(0u32, |v, x| v.wrapping_mul(31).wrapping_add(x));
        data.extend([signature, r.phase, r.a, r.b, r.c, r.d]);
        for f in [j.origin, j.width, j.used, r.x, r.y] {
            data.extend([f.to_bits() as u32, (f.to_bits() >> 32) as u32]);
        }
        if (r.phase == 27 && r.a == 1) || ((r.phase == 28 || r.phase == 29) && r.a == 0) {
            data.extend([
                line.cell_start,
                line.cell_end,
                line.byte_start,
                line.byte_end,
                line.source_start,
                line.source_end,
                line.used as u32,
                line.height as u32,
                line.baseline as u32,
                line.forced as u32,
                line.next,
            ]);
        }
    });
}

#[cfg(test)]
fn te_walk_tape(_: usize) -> Vec<u32> {
    REPLIES.with_borrow_mut(std::mem::take)
}
