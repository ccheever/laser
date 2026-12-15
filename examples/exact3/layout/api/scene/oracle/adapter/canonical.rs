use crate::scene_wire as w;

pub fn canonicalize_fragment_tree(arena: &FragmentArena, root: FragmentId) -> CanonicalTree {
    let mut refs = vec![];
    let mut data = vec![0];
    let mut add = |id: u32, payload: Vec<u64>| {
        let at = data.len() as u64;
        data.extend([id as u64, payload.len() as u64]);
        data.extend(payload);
        at
    };
    for (id, (f, _)) in arena.store.borrow().fragments.iter() {
        let id = u32::try_from(id).unwrap();
        let p = w::words((id as usize).checked_add(1).unwrap(), 7) - 7;
        if refs.len() < p + 7 {
            refs.resize(p + 7, 0)
        }
        let s = arena.space(f.key.0);
        refs[p] = add(id, w::fragment(f));
        refs[p + 1] = add(f.key.0 .0, w::space(&s).to_vec());
        for (off, ex, token) in [
            (2, s.exclusions, s.incoming_break),
            (4, f.exclusions_out, f.break_token),
        ] {
            if let Some(e) = ex {
                refs[p + off] = add(e.0, w::exclusion(&arena.exclusions(e)))
            }
            if let Some(t) = token {
                refs[p + off + 1] = add(
                    t.0,
                    arena.break_token(t).into_iter().map(u64::from).collect(),
                )
            }
        }
        if let Some(l) = f.lines {
            refs[p + 6] = add(l.0, w::lines(&arena.lines(l)))
        }
    }
    let n = refs.len() / 7;
    let mut table = vec![0; w::words(6usize.checked_add(w::words(n, 10)).unwrap(), 1)];
    assert!(
        scene_k::la_canonicalize_fragment_tree(
            root.0,
            &refs,
            &mut data,
            &mut vec![0; n],
            &mut vec![0; n],
            &mut table,
            &mut vec![0; w::words(n, 20)]
        )
        .unwrap(),
        "unknown fragment"
    );
    let domain = |i: usize| {
        let p = 6 + i * n * 2;
        table[p..p + usize::try_from(table[i + 1]).unwrap()]
            .iter()
            .map(|&at| {
                let at = usize::try_from(at).unwrap();
                (
                    data[at] as u32,
                    &data[at + 2..at + 2 + usize::try_from(data[at + 1]).unwrap()],
                )
            })
    };
    let fragments = domain(0)
        .map(|(id, r)| {
            let mut f = (*arena.get(FragmentId(id))).clone();
            f.key.0 = SpaceId(r[1] as u32);
            f.children = r[26..26 + w::words(r[4].try_into().unwrap(), 2)]
                .chunks_exact(2)
                .map(w::placed)
                .collect();
            f.lines = w::some(r[5]).map(LinesId);
            f.exclusions_out = w::some(r[21]).map(ExclusionSpaceId);
            f.break_token = w::some(r[22]).map(BreakTokenId);
            f
        })
        .collect();
    let spaces = domain(1)
        .map(|(id, r)| {
            let mut s = arena.space(SpaceId(id));
            s.exclusions = (r[27] != 0).then(|| ExclusionSpaceId(r[28] as u32));
            s.incoming_break = (r[32] != 0).then(|| BreakTokenId(r[33] as u32));
            s
        })
        .collect();
    CanonicalTree {
        root: FragmentId(table[0] as u32),
        fragments,
        spaces,
        exclusions: domain(2)
            .map(|(id, _)| arena.exclusions(ExclusionSpaceId(id)))
            .collect(),
        lines: domain(3).map(|(id, _)| arena.lines(LinesId(id))).collect(),
        breaks: domain(4)
            .map(|(id, _)| arena.break_token(BreakTokenId(id)))
            .collect(),
    }
}
