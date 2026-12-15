// Compare cold revalidation through publication, with no previous tree.
// Canonicalization, registry construction and tree setup are untimed.
include!(concat!(env!("GEOMETRY_WORK"), "/lane_fixture.rs"));

fn batch(
    k: bool,
    flex: bool,
    seed: usize,
    check: bool,
) -> (u128, u64, Vec<(CanonicalTree, u32, u32)>) {
    let mut t = SimpleTree::default();
    let n = [20, 32, 64, 80, 100, 128, 160, 256][seed % 8];
    let mut style = BoxStyle {
        display: Display::Grid,
        ..Default::default()
    };
    style.grid.columns = vec![len(100.); 4];
    if flex {
        style.grid.columns = vec![GridTrackSize::Fr(1.); 4];
    }
    style.gap = [LengthValue::Px(3.); 2];
    let root = t.insert(None, style);

    for i in 0..n {
        let mut s = BoxStyle {
            display: Display::Block,
            ..Default::default()
        };
        if i % 4 == 3 {
            s.size[1] = LengthValue::Px(24.);
        } else {
            s.padding[2] = LengthValue::Px(2.);
        }
        if flex && i % 11 == 8 {
            s.grid_item.placement[0] = [GridLine::Auto, GridLine::Span(2)];
        }
        t.insert(Some(root), s);
    }
    let mut registry = SolverRegistry::new(|_, kind| Ok(Box::new(TestLeaf(kind.clone()))));
    if k {
        grid_with_geometry::register_grid(&mut registry)
    } else {
        exact_layout_grid::register_grid(&mut registry)
    }
    exact_layout_block::register_block(&mut registry);
    let mut job = LayoutReleases::default().into_job(1, 1, t, registry);
    let slices = LayoutCheckpoints::default();
    let sp = ConstraintSpace {
        available: [Available::Definite(px(409)), Available::MaxContent],
        percent_basis: [Some(px(409)), None],
        ..Default::default()
    };
    let roots = [(root, sp, Solver::Grid)];
    let mut elapsed = 0;
    let mut trace = Vec::new();
    let mut checksum = 0u64;
    {
        let start = std::time::Instant::now();
        job.begin_txn();
        let mut credit = Budget::new(u32::MAX);
        let answer = {
            let mut task = pin!(job.txn_revalidate_roots(&roots, &slices));
            slices.run_to_completion(task.as_mut(), &mut credit)
        }
        .unwrap();
        while !job.commit_txn(&mut Budget::new(u32::MAX)) {}
        elapsed += start.elapsed().as_nanos();
        let id = job.accepted_fragment(root).unwrap();
        if check {
            trace.push((
                strip_epochs(canonicalize_fragment_tree(job.arena(), id)),
                credit.spent,
                answer.child_questions,
            ));
        }
        job.arena().with(id, |f| {
            checksum = checksum
                .wrapping_mul(31)
                .wrapping_add(f.size.height.raw() as u64);
            checksum = checksum
                .wrapping_mul(31)
                .wrapping_add(f.children.len() as u64);
        });
    }
    (elapsed, checksum, trace)
}

fn timed(k: bool, flex: bool) -> (u128, u64) {
    let mut time = 0;
    let mut checksum = 0u64;
    for seed in 0..64 {
        let (n, h, _) = batch(k, flex, seed, false);
        time += n;
        checksum = checksum.wrapping_mul(37).wrapping_add(h);
    }
    (time, checksum)
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let flex = name.ends_with("flex");
    if let Some(arm) = std::env::args().nth(2) {
        println!("{}", timed(arm == "k", flex).1);
        return;
    }
    for seed in 0..16 {
        let r = batch(false, flex, seed, true);
        let k = batch(true, flex, seed, true);
        for (step, (a, b)) in r.2.iter().zip(&k.2).enumerate() {
            assert_eq!(a, b, "seed {seed}, turn {step}");
        }
        assert_eq!(r.1, k.1);
        assert_eq!(r.2.len(), 1);
        assert_eq!(k.2.len(), 1);
    }
    println!("pair,first,iterations,rust_ns,k_ns,rust_control_ns,checksum");
    for pair in 1..=15 {
        let k_first = pair % 2 == 0;
        let a = timed(k_first, flex);
        let b = timed(!k_first, flex);
        let c = timed(false, flex);
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, c.1);
        let (r, k, first) = if k_first { (b, a, "k") } else { (a, b, "rust") };
        println!("{pair},{first},64,{},{},{},{}", r.0, k.0, c.0, r.1);
    }
}
