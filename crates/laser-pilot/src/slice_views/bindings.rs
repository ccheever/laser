//! @ref LLP 0046.045.002#revision-after-panel-review — compare a
//! callee's actual read-only loans to roots retained by the test driver.
//! One closed call chain per trial. Never infer identity from slice contents.
use super::*;
use crate::{ExecOutcome, PilotState};
use laser_ir::{IrFunction, IrModule, ScalarTy};
use laser_syntax::compact::lower_selection;

struct Loan {
    backing: Arc<Buffer>,
    range: Range<usize>,
}

impl Loan {
    fn expect(root: &Val, range: Range<usize>) -> Self {
        let Val::View(root) = root else {
            panic!("unshared fixture")
        };
        assert!(
            root.range.start <= range.start
                && range.start <= range.end
                && range.end <= root.range.end
        );
        Self {
            backing: root.buffer.clone(),
            range,
        }
    }
    fn matches(&self, arg: &Val) -> bool {
        matches!(arg, Val::View(view) if Arc::ptr_eq(&self.backing,&view.buffer) &&
            self.range == view.range)
    }
}

#[derive(Debug, PartialEq)]
enum Verdict {
    Match,
    Wrong { visit: usize, slot: usize },
    Unsupported,
    Incomplete,
    Excess,
    Unvisited,
}

pub(crate) struct Replay {
    target: &'static str,
    first: usize,
    expected: Vec<Vec<Loan>>,
    visits: usize,
    fault: Option<Val>,
    error: Option<Verdict>,
}

impl Replay {
    // Perturb the evaluated arguments upstream of Pilot's normal frame builder.
    // This is separate from the read-only observer below.
    pub(crate) fn perturb(&mut self, f: &IrFunction, args: &mut [Val]) {
        if self.visits == 1
            && f.name == self.target
            && let Some(other) = self.fault.take()
        {
            args[self.first] = other;
        }
    }

    pub(crate) fn visit(&mut self, f: &IrFunction, env: &[Val]) {
        if f.name != self.target {
            return;
        }
        self.visits += 1;
        if self.error.is_some() {
            return;
        }
        let Some(slots) = self.expected.get(self.visits - 1) else {
            self.error = Some(Verdict::Excess);
            return;
        };
        // Source formals and element units fixed by these two fixtures.
        // Pilot builds env via f.params. Locate the value by the declared
        // source name independently, so a swapped parameter map fails.
        let (names, elem): (&[&str], _) = match self.target {
            "step" => (&["p", "q", "r", "s", "kill", "usebits"], ScalarTy::U64),
            "peek" => (&["xs"], ScalarTy::U32),
            _ => {
                self.error = Some(Verdict::Unsupported);
                return;
            }
        };
        if self.first + slots.len() != names.len() || names.len() != f.params.len() {
            self.error = Some(Verdict::Unsupported);
            return;
        }
        for (slot, name) in names.iter().enumerate() {
            let mut decls = f
                .locals
                .iter()
                .enumerate()
                .filter(|(_, l)| l.is_param && l.name == *name);
            let (id, decl) = decls.next().expect("source formal disappeared");
            assert!(decls.next().is_none());
            if decl.mode != ParamMode::In
                || decl.id.0 as usize != id
                || f.params[slot] != decl.id
                || (slot >= self.first
                    && (decl.ty
                        != (Ty::Slice {
                            elem,
                            writable: false,
                        })
                        || !slots[slot - self.first].matches(&env[id])))
            {
                self.error = Some(Verdict::Wrong {
                    visit: self.visits,
                    slot,
                });
                return;
            }
        }
    }

    fn verdict(self) -> Verdict {
        if let Some(why) = self.error {
            return why;
        }
        if self.visits == 0 {
            return Verdict::Unvisited;
        }
        if self.visits != self.expected.len() {
            return Verdict::Incomplete;
        }
        Verdict::Match
    }
}

fn shared(xs: &[u64]) -> Val {
    let mut v = Val::Slice(xs.iter().map(|x| Val::Int((*x).into())).collect());
    v.share();
    v
}

fn checked(source: &str) -> IrModule {
    let beam = lower_selection(source).unwrap().0;
    let module = laser_ir::elaborate_k("loans", &beam, &[], None).0;
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    module
}

fn run(m: &IrModule, name: &str, args: &mut [Val], spec: Replay) -> (ExecOutcome, Verdict) {
    // The runner only retains the expected two visits. A missing, extra
    // or empty stream cannot produce a successful verdict.
    assert!(spec.expected.len() <= 2 && spec.expected.iter().all(|v| (1..=2).contains(&v.len())));
    let mut pilot = PilotState::new(m, 10000);
    pilot.binding = Some(Box::new(spec));
    let answer = pilot.eval_fn(name, args);
    let observed = pilot.binding.take().unwrap();
    if name == "chain" && matches!(answer, ExecOutcome::Return(Val::Int(3))) {
        assert_eq!(observed.visits, 3); // sticky first mismatch, extra visit still counted
    }
    (answer, observed.verdict())
}

#[test]
fn step_observes_a_second_visit_even_when_the_bits_match() {
    let src = include_str!("../../../../examples/ibex3/bytecode/carry.lsrk");
    let m = checked(src.split("const NONE:").next().unwrap());
    let kill = [1, 2, 4, 8, 0, 0, 0, 0];
    let uses = [0, 0, 0, 0, 15, 15, 15, 15];
    for (replacement, want) in [
        (None, Verdict::Match),
        (Some(shared(&kill)), Verdict::Wrong { visit: 2, slot: 4 }),
        (Some(shared(&[0; 8])), Verdict::Wrong { visit: 2, slot: 4 }),
    ] {
        let mut args = [
            shared(&kill),
            shared(&uses),
            shared(&[0; 8]),
            shared(&[0; 8]),
        ];
        let different = replacement.as_ref().is_some_and(|v| v == &shared(&[0; 8]));
        let expected = [4, 0]
            .into_iter()
            .map(|i| vec![Loan::expect(&args[0], i..8), Loan::expect(&args[1], i..8)])
            .collect();
        let spec = Replay {
            target: "step",
            first: 4,
            expected,
            visits: 0,
            fault: replacement,
            error: None,
        };
        let mut normal = args.clone();
        let baseline = PilotState::new(&m, 10000).eval_fn("run", &mut normal);
        let (answer, binding) = run(&m, "run", &mut args, spec);
        assert_eq!(baseline, answer);
        assert_eq!(binding, want);
        assert_eq!(answer, ExecOutcome::Return(Val::Int(1)));
        let mut inside = [0; 8];
        let mut after = [0; 8];
        for i in (0..8).rev() {
            let next = inside.get(i + 4).copied().unwrap_or(0);
            after[i] = next & !kill[i];
            inside[i] = after[i] | uses[i];
        }
        let mut x = shared(&inside);
        let mut y = shared(&after);
        x.make_owned();
        y.make_owned();
        assert_eq!(normal[2..], [x, y]);
        assert_eq!(args[2..] != normal[2..], different);
        if different {
            let mut wrong_inside = shared(&[15; 8]);
            let mut wrong_after = shared(&[15, 15, 15, 15, 0, 0, 0, 0]);
            wrong_inside.make_owned();
            wrong_after.make_owned();
            assert_eq!(args[2..], [wrong_inside, wrong_after]);
        } else if binding == Verdict::Match {
            // Corrupt just the output. The binding check cannot catch it.
            args.swap(2, 3);
            assert_ne!(args[2..], normal[2..]);
        }
    }
}

#[test]
fn identical_read_loans_are_legal_but_swapped_formals_are_not() {
    let src = include_str!("../../../../examples/ibex3/bytecode/carry.lsrk");
    let mut m = checked(src.split("const NONE:").next().unwrap());
    for swap in [false, true] {
        if swap {
            m.functions
                .iter_mut()
                .find(|f| f.name == "step")
                .unwrap()
                .params
                .swap(4, 5);
        }
        let root = shared(&[7; 8]);
        let mut args = [root.clone(), root.clone(), shared(&[0; 8]), shared(&[0; 8])];
        let expected = [4, 0]
            .into_iter()
            .map(|i| vec![Loan::expect(&root, i..8), Loan::expect(&root, i..8)])
            .collect();
        let spec = Replay {
            target: "step",
            first: 4,
            expected,
            visits: 0,
            fault: None,
            error: None,
        };
        let (answer, verdict) = run(&m, "run", &mut args, spec);
        assert_eq!(answer, ExecOutcome::Return(Val::Int(1)));
        assert_eq!(
            verdict,
            if swap {
                Verdict::Wrong { visit: 1, slot: 4 }
            } else {
                Verdict::Match
            }
        );
    }
}

#[test]
fn chain_replays_the_actual_window_and_requires_exact_coverage() {
    let original = include_str!("../../../../examples/direct/holdouts/chain.lsrk");
    let src = format!(
        "fn peek(xs:Slice[u32])->u32:\n  facets no_gc, fuel\n  return xs[0]\n{}",
        original.replace("node=links[node]", "node=peek(xs:links.tail(node))")
    );
    let m = checked(&src);
    let end = u32::MAX as u64;
    let links = [1, end, end];
    for (case, want, result) in [
        (0, Verdict::Match, 2),
        (1, Verdict::Wrong { visit: 2, slot: 0 }, 2),
        (2, Verdict::Wrong { visit: 2, slot: 0 }, 3),
        (3, Verdict::Wrong { visit: 2, slot: 0 }, 2),
        (4, Verdict::Excess, 2),
        (5, Verdict::Unvisited, 0),
        (6, Verdict::Incomplete, 1),
        (7, Verdict::Match, 2),
        (8, Verdict::Unsupported, 2),
    ] {
        let start = match case {
            5 => end,
            6 => 1,
            _ => 0,
        };
        let mut root = shared(&links);
        let fault = match case {
            1 => Some(shared(&links).window(1, true).unwrap()),
            2 => Some(shared(&[1, 2, end]).window(1, true).unwrap()),
            3 => Some(root.window(2, true).unwrap()),
            7 => Some(root.window(1, true).unwrap()),
            _ => None,
        };
        let expected = [if case == 6 { 1 } else { 0 }, 1]
            .into_iter()
            .take(if case == 4 { 1 } else { 2 })
            .map(|i| vec![Loan::expect(&root, i..3)])
            .collect();
        let spec = Replay {
            target: "peek",
            first: usize::from(case == 8),
            expected,
            visits: 0,
            fault,
            error: None,
        };
        let mut args = [root, Val::Int(start.into()), Val::Int(5)];
        let (answer, binding) = run(&m, "chain", &mut args, spec);
        assert_eq!(binding, want, "case {case}");
        assert_eq!(answer, ExecOutcome::Return(Val::Int(result)), "case {case}");
    }
}
