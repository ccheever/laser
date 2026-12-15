// Both builds share a layout API. The canonical comparison is outside the
// timed region. A trial times each edit through commit or rollback.
include!(concat!(env!("GEOMETRY_WORK"), "/lane_fixture.rs"));

fn batch(
    k: bool,
    dense: bool,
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
    if dense {
        style.grid_container.auto_flow.packing = GridPacking::Dense;
        style.grid.rows = vec![len(48.); n / 2];
    }
    style.gap = [LengthValue::Px(3.); 2];
    let root = t.insert(None, style);
    let mut ids = Vec::new();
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
        if dense && i % 11 == 8 {
            s.grid_item.placement[0] = [GridLine::Auto, GridLine::Span(2)];
        }
        ids.push(t.insert(Some(root), s));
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
    for step in 0..=32 {
        let start = std::time::Instant::now();
        job.begin_txn();
        if step > 0 {
            let mut change = |index: usize| {
                let id = ids[index % n];
                let mut style = job.tree().style(id).clone();
                if dense {
                    style.size[0] = LengthValue::Px(50. + (step % 30) as f32);
                } else {
                    style.margin[2] = LengthValue::Px(if step % 2 == 1 { 19. } else { 0. });
                }
                job.txn_set_style(id, style);
            };
            let first = 4 * ((seed + step / 2) % (n / 4)) + 3;
            change(first);
            if dense {
                change(first + 7);
            }
        }
        let mut credit = Budget::new(u32::MAX);
        let answer = {
            let mut task = pin!(job.txn_revalidate_roots(&roots, &slices));
            slices.run_to_completion(task.as_mut(), &mut credit)
        }
        .unwrap();
        if step > 0 && step % 7 == 0 {
            while job.rollback_txn(&mut Budget::new(u32::MAX)).is_none() {}
        } else {
            while !job.commit_txn(&mut Budget::new(u32::MAX)) {}
        }
        if step > 0 {
            elapsed += start.elapsed().as_nanos();
        }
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

fn timed(k: bool, dense: bool) -> (u128, u64) {
    let mut time = 0;
    let mut checksum = 0u64;
    for seed in 0..8 {
        let (n, h, _) = batch(k, dense, seed, false);
        time += n;
        checksum = checksum.wrapping_mul(37).wrapping_add(h);
    }
    (time, checksum)
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let dense = name.ends_with("dense");
    if let Some(arm) = std::env::args().nth(2) {
        println!("{}", timed(arm == "k", dense).1);
        return;
    }
    for seed in 0..16 {
        let r = batch(false, dense, seed, true);
        let k = batch(true, dense, seed, true);
        for (step, (a, b)) in r.2.iter().zip(&k.2).enumerate() {
            assert_eq!(a, b, "seed {seed}, turn {step}");
        }
        assert_eq!(r.1, k.1);
        assert_eq!(r.2.len(), 33);
        assert_eq!(k.2.len(), 33);
    }
    println!("pair,first,iterations,rust_ns,k_ns,rust_control_ns,checksum");
    for pair in 1..=15 {
        let k_first = pair % 2 == 0;
        let a = timed(k_first, dense);
        let b = timed(!k_first, dense);
        let c = timed(false, dense);
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, c.1);
        let (r, k, first) = if k_first { (b, a, "k") } else { (a, b, "rust") };
        println!("{pair},{first},256,{},{},{},{}", r.0, k.0, c.0, r.1);
    }
}
