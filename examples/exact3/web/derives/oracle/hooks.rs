// Appended inside the reference module so private hook lists remain private.
fn check(plan: &Plan, mode: u32, source: &str) {
    let expected = match mode {
        0 | 2 => wire(plan, source.into()),
        1 => turn(plan, source.into()),
        3 => runtime(plan, source.into()),
        4 => instrument(source),
        _ => unreachable!(),
    };
    let mut dst = vec![0; source.len() + 8192];
    let mut problem = [u32::MAX];
    let n = crate::web_leaf_updates_emit(
        mode,
        plan.flags,
        source.as_bytes(),
        &plan.selected,
        &mut problem,
        &mut dst,
    )
    .unwrap();
    let (bad, text) = match expected {
        Ok(text) => (false, text),
        Err(text) => (true, text),
    };
    let len = if bad {
        assert_eq!(n, -3);
        crate::web_derives_hook_error(problem[0], &mut dst).unwrap()
    } else {
        n
    };
    assert_eq!(len, text.len() as i64, "mode {mode} flags {}", plan.flags);
    assert_eq!(std::str::from_utf8(&dst[..len as usize]).unwrap(), text);
    println!(
        "leaf\t{mode}\t{}\t{}\t{}\t{}",
        plan.flags,
        crate::hex(source),
        bad as u8,
        crate::hex(&text)
    );
}

fn corrupt(plan: &Plan, mode: u32, src: &str, hooks: &[&str]) {
    check(plan, mode, src);
    for key in hooks {
        for replacement in [String::new(), key.repeat(2)] {
            check(plan, mode, &src.replace(key, &replacement));
        }
    }
}

pub(super) fn cases(p: &mut Plan) {
    p.selected.clear();
    check(p, 0, "unselected");
    p.selected = vec![0, 2, 12];
    corrupt(
        p,
        1,
        include_str!("mutation.js"),
        &["/*turn.validate*/prepared=view();"],
    );
    corrupt(p, 4, include_str!("leaf-updates.js"), WORK);
    for flat in [false, true] {
        p.facts.flat_view.set(flat);
        p.flags = flat as u32;
        let region = crate::bindings::region_store(flat);
        let anchors: Vec<_> = HOOKS
            .iter()
            .map(|pair| pair.0)
            .chain([region.as_str()])
            .collect();
        corrupt(p, 2, &anchors.join("\n"), &anchors);
    }
    for flags in 0..64 {
        p.flags = flags;
        p.facts.flat_view.set(flags & 1 != 0);
        p.facts.development = flags & 4 != 0;
        p.facts.covered_regions.set(flags & 32 != 0);
        let caches = crate::bindings::cache_declarations(p);
        if flags == 0 || flags == 63 {
            corrupt(p, 3, caches, &[caches]);
            let miss = format!("{}?", &caches[..caches.len() - 1]);
            check(p, 3, &miss);
            check(p, 3, &format!("{miss}é{caches}"));
        } else {
            check(p, 3, &format!("head{caches}tail"));
        }
    }
}

pub(super) fn generated(plan: &Plan, mode: u32, text: &str) -> Result<String, String> {
    match mode {
        1 => turn(plan, text.to_owned()),
        2 => wire(plan, text.to_owned()),
        3 => runtime(plan, text.to_owned()),
        4 => instrument(text),
        _ => unreachable!(),
    }
}
