#[test]
fn empty_slot_samples() {
    let v = SimpleItem::EMPTY;
    let mut q = vec![v.node.index, v.node.generation];
    for s in [v.padding, v.border] {
        q.extend([s.top, s.right, s.bottom, s.left].map(|x| x.raw() as u32));
    }
    for s in [&v.edges[..], &v.margin, &v.min] {
        q.extend(s.iter().map(|x| x.raw() as u32));
    }
    for s in [v.max, v.size] {
        q.extend(s.map(|x| x.0 as u32));
    }
    let p = v.through.to_bits();
    let r = v.prebuilt_overflow;
    q.extend([
        v.align as u32,
        v.child_display as u32,
        v.prebuilt_proof as u32,
        v.flags as u32,
        v.auto_margin as u32,
        v.viol_sign as u32,
        v.frozen as u32,
        v.obs_flags as u32,
        v.obs_serial as u32,
        (v.obs_serial >> 32) as u32,
        v.grow.to_bits(),
        v.shrink.to_bits(),
        p as u32,
        (p >> 32) as u32,
    ]);
    q.extend([v.base, v.min_content_main, v.hypothetical, v.target].map(|x| x.raw() as u32));
    q.extend([v.cross_known.0 as u32, v.cross_used.raw() as u32]);
    q.extend(
        [
            v.prebuilt_size[0],
            v.prebuilt_size[1],
            r.x,
            r.y,
            r.width,
            r.height,
        ]
        .map(|x| x.raw() as u32),
    );
    for x in [v.prebuilt_baselines.first, v.prebuilt_baselines.last] {
        q.extend([x.is_some() as u32, raw(x)]);
    }
    q.extend([v.nat_min_w, v.nat_w, v.nat_h].map(|x| x.raw() as u32));
    q.push(v.nat_block_cap.0 as u32);
    for x in [v.nat_baseline, v.baseline] {
        q.extend([x.is_some() as u32, raw(x)]);
    }
    assert_eq!(q.len(), 60);
    save_s(36, &[], &q);
    let mut lines = SmallLines::new_one();
    for i in 0..20 {
        if i != 0 {
            lines.push(SimpleLine {
                start: i,
                end: i,
                ..Default::default()
            });
        }
        let v = *lines.last_mut();
        let g = v.grow_total.to_bits();
        save_s(
            37,
            &[i as u32],
            &[
                v.start as u32,
                v.end as u32,
                v.extras as u32,
                (v.extras >> 32) as u32,
                v.hyp_sum as u32,
                (v.hyp_sum >> 32) as u32,
                g as u32,
                (g >> 32) as u32,
                v.grow_clamped as u32,
                v.any_shrink as u32,
                v.auto_main_margins as u32,
                v.cross.raw() as u32,
                v.ascent.is_some() as u32,
                raw(v.ascent),
                v.descent.raw() as u32,
                v.main_used as u32,
                (v.main_used >> 32) as u32,
                v.offset as u32,
                (v.offset >> 32) as u32,
            ],
        );
        save_s(38, &[lines.as_slice().len() as u32], &[v.start as u32]);
    }
}
