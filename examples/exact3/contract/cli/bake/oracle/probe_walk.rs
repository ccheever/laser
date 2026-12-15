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
