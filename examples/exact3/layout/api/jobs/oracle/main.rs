use exact_layout::*;
use std::task::Poll as FuturePoll;

include!("fixtures.rs");
include!("pair.rs");
fn main() {
    jobs::vectors();
    pair_vectors();
    let registry = SolverRegistry::new(|_, _| Err(LayoutRefusal::UnlinkedSolver("block")));
    let fixture = include_str!(env!("JOBS_TEST"));
    for solver in [
        Solver::Block,
        Solver::Flex,
        Solver::Grid,
        Solver::Table,
        Solver::Sticky,
        Solver::Columns,
        Solver::Shapes,
        Solver::Balance,
    ] {
        let Err(LayoutRefusal::UnlinkedSolver(name)) = registry.factory(solver)(
            NodeKey::default(),
            &QuestionKind::Layout(Default::default()),
        ) else {
            panic!()
        };
        if solver != Solver::Block {
            assert!(fixture.contains(&format!("(Solver::{solver:?}, \"{name}\")")));
        }
        println!("name {} {name}", solver as u32);
    }
    for n in [0, 1, 2, 7, 64, 65] {
        for extra in [0, 1, 5] {
            let c = LayoutCheckpoints::default();
            let mut b = Budget::new(n + extra);
            let mut task = std::pin::pin!(async {
                for _ in 0..n {
                    c.charge().await;
                }
            });
            c.run_to_completion(task.as_mut(), &mut b);
            println!("finish {} {n} {} {}", n + extra, b.remaining, b.spent);
        }
    }
    let mut seed = 0xa781u32;
    for i in 0..48 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let units = [0, 1, 2, 3, u32::MAX, seed][i % 6];
        let mut b = Budget::new(units);
        b.spent = [0, u32::MAX, u32::MAX - 1, seed][i / 6 % 4];
        let c = LayoutCheckpoints::default();
        let n = (seed >> 17) % 4;
        let mut task = std::pin::pin!(async {
            for _ in 0..n {
                c.charge().await;
            }
        });
        for done in 0..=n {
            let n = n - done;
            let old = b;
            let ready = matches!(c.poll(task.as_mut(), &mut b), FuturePoll::Ready(()));
            println!(
                "poll {} {} {n} {ready} {} {}",
                old.remaining, old.spent, b.remaining, b.spent
            );
            if ready || b.remaining == 0 {
                break;
            }
        }
    }

    for n in [0, 1, 31, 32, 33, 63, 64, 65, 514] {
        for units in [0, 1, 2, 3, 16, 17, 18] {
            let mut t = SimpleTree::default();
            for _ in 0..n {
                t.insert(None, BoxStyle::default());
            }
            let r = LayoutReleases::default()
                .into_job(1, 0, t, SolverRegistry::new(|_, _| unreachable!()))
                .retire();
            let mut b = Budget::new(units);
            let done = r.step(&mut b);
            println!("release {n} {units} {} {} {done}", b.remaining, b.spent);
        }
    }
    chain_vectors();
}
