pub fn probe_walk(r: &mut BakedSession, vp: (f32, f32)) {
    fn order(r: &BakedSession) {
        let s = crate::walk_loan::forest(r, r.sites.len());
        crate::vector(
            "preorder",
            &s,
            &r.preorder_ids()
                .into_iter()
                .flat_map(u32::to_le_bytes)
                .collect::<Vec<_>>(),
        );
    }
    order(r);
    let old = r.roots.clone();
    r.roots.push(u32::MAX - 1);
    order(r);
    let mut s = crate::walk_loan::requests(r, vp);
    for (i, id) in r.roots().into_iter().enumerate() {
        s[4..8].copy_from_slice(&(i as u32).to_le_bytes());
        let mut a = [0, id, vp.0.to_bits(), vp.1.to_bits()];
        crate::vector(
            "request",
            &s,
            &a.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>(),
        );
        if let Err(message) = r.compute_layout(id, vp.0, vp.1) {
            s[8] = 1;
            let site = r.site_of(id).map_or(!0, |x| x.0);
            a = [1, site, 0, 0];
            crate::vector(
                "request",
                &s,
                &a.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>(),
            );
            let mut input = vec![0; 16];
            input[..4].copy_from_slice(&site.to_le_bytes());
            input[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
            input.extend(message.as_bytes());
            if let Err(crate::BakeError::Lint { site, id, message }) =
                crate::bake_lint::lint_at(r, vp, true)
            {
                let mut answer = site.map_or(!0, |x| x.0).to_le_bytes().to_vec();
                answer.extend(id.as_bytes());
                answer.push(0);
                answer.extend(message.as_bytes());
                crate::vector("lint", &input, &answer);
            } else {
                panic!("unknown root accepted")
            }
            break;
        }
    }
    r.roots = old;
    let mut complete = crate::walk_loan::requests(r, vp);
    complete[4..8].copy_from_slice(&(r.roots.len() as u32).to_le_bytes());
    crate::vector("request", &complete, &[]);
}

// Hold the layout effect fixed while the original lint implementation
// consumes generated frame values. Record its request before returning.
pub fn generated_walk(r: &mut BakedSession, x: u32, y: u32) {
    let old = r.roots.clone();
    r.roots.push(x | 0x80000000);
    let s = crate::walk_loan::forest(r, r.sites.len());
    let a: Vec<_> = r
        .preorder_ids()
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
    crate::vector("preorder", &s, &a);
    r.roots = old;
    let vp = ((x % 4096) as f32 + 0.5, (y % 8192) as f32 + 0.5);
    r.frames.insert(
        2,
        Frame {
            x: 0.,
            y: 0.,
            width: f32::from_bits(x),
            height: f32::from_bits(y),
        },
    );
    let answered = x & 4 != 0;
    let mut trace = crate::sample_lint::Replay(r, vec![]);
    let result = crate::sample_lint::lint_at(&mut trace, vp, answered);
    let replies = trace.1;
    let mut s = crate::walk_loan::requests(r, vp);
    for (i, (root, w, h)) in replies.into_iter().enumerate() {
        s[4..8].copy_from_slice(&(i as u32).to_le_bytes());
        let d: Vec<_> = [0, root, w.to_bits(), h.to_bits()]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        crate::vector("request", &s, &d);
    }
    let mut answer = vec![];
    match result {
        Ok(()) => {}
        Err(crate::BakeError::Lint { site, id, message }) => {
            answer.extend(site.map_or(!0, |x| x.0).to_le_bytes());
            answer.extend(id.as_bytes());
            answer.push(0);
            answer.extend(message.as_bytes());
        }
        e => panic!("{e:?}"),
    }
    crate::vector("lint", &crate::lint_loan::pack(r, vp, answered), &answer);
}
