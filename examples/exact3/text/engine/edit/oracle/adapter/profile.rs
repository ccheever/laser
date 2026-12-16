extern crate te_edit_profile;

struct Artifact {
    prepared: Prepared,
    profile: core::cell::RefCell<te_edit_profile::host::Session>,
}
impl core::ops::Deref for Artifact {
    type Target = Prepared;
    fn deref(&self) -> &Prepared {
        &self.prepared
    }
}
fn edit_id(x: Option<usize>) -> u32 {
    x.map_or(u32::MAX, |v| v.try_into().unwrap())
}
impl Artifact {
    fn new(p: Prepared) -> Rc<Self> {
        let mut profile = te_edit_profile::host::Session::new(1).unwrap();
        profile.create(0).unwrap();
        let data = p.edit.as_ref().expect("editable paragraph");
        let flow = &p.flow;
        for chunk in (0..flow.cells.len()).step_by(512) {
            let rows: Vec<_> = (chunk..(chunk + 512).min(flow.cells.len()))
                .map(|i| {
                    [
                        flow.byte(i) as u32,
                        flow.byte(i + 1) as u32,
                        flow.source_start(i).try_into().unwrap(),
                        flow.source_end(i).try_into().unwrap(),
                        flow.cells[i].ch() as u32,
                        p.bidi.level(i).map_or(255, u32::from),
                        edit_id(p.itemization.context(i)),
                    ]
                })
                .collect();
            assert!(profile.cells(0, rows.as_flattened()).unwrap());
        }
        let ranges: Vec<_> = p
            .runs
            .iter()
            .map(|r| {
                [
                    r.run.bytes.start as u32,
                    r.run.bytes.end as u32,
                    r.run.script as u32,
                ]
            })
            .collect();
        let cps: Vec<_> = data.checkpoints.iter().map(|c| c.byte as u32).collect();
        let breaks: Vec<_> = p.breaks.iter().map(|b| b.byte() as u32).collect();
        let parents: Vec<_> = p
            .itemization
            .boxes
            .iter()
            .flat_map(|b| {
                [
                    edit_id(b.parent),
                    b.cells.start.try_into().unwrap(),
                    b.cells.end.try_into().unwrap(),
                ]
            })
            .collect();
        assert!(profile
            .tables(
                0,
                ranges.as_flattened(),
                &data.cluster_starts,
                &cps,
                &breaks,
                &parents
            )
            .unwrap());
        use crate::shaping::SafeBits;
        for r in p.runs.iter() {
            let (tag, words): (u32, &[u64]) = match &r.safe {
                SafeBits::AllUnsafe => (0, &[]),
                SafeBits::AllSafe => (1, &[]),
                SafeBits::Inline(w) => (2, core::slice::from_ref(w)),
                SafeBits::Heap(w) => (3, w),
            };
            let glyphs: Vec<u32>;
            let clusters = if let Some(c) = r.clusters.as_deref() {
                c
            } else {
                glyphs = r.glyphs.iter().map(|g| g.cluster).collect();
                &glyphs
            };
            assert!(profile.retain(0, tag, words, clusters).unwrap());
        }
        Rc::new(Self {
            prepared: p,
            profile: core::cell::RefCell::new(profile),
        })
    }
}
fn restart(p: &Artifact, byte: usize) -> Option<Restart> {
    let mut dst = [0; 6];
    let run = p
        .profile
        .borrow_mut()
        .checkpoint(
            0,
            p.flow.text.as_bytes(),
            byte.try_into().unwrap(),
            p.itemization.committed_through.try_into().unwrap(),
            p.styles[0].unicode_bidi == UnicodeBidi::Normal,
            &mut dst,
        )
        .unwrap();
    if run < 0 {
        return None;
    }
    let edit = p.edit.as_ref().unwrap();
    let mut boxes = vec![];
    let mut current = dst[5];
    while current != u32::MAX {
        let b = &p.itemization.boxes[current as usize];
        boxes.push((b.node, b.direction, b.align, b.style, b.culled));
        current = p.profile.borrow_mut().parent(0, current).unwrap()
    }
    boxes.reverse();
    let (breaker, after_lookahead) = edit.break_states[dst[1] as usize];
    let level = |n: u32| (n != 255).then_some(n as u8);
    Some(Restart {
        boxes,
        bidi: edit.checkpoints[dst[0] as usize].clone(),
        breaker,
        after_lookahead,
        next_script: dst[2],
        next_level: level(dst[3]),
        previous_level: level(dst[4]),
    })
}
