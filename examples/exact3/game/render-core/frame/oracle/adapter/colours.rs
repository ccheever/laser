    let mut names = Names::default();
    let mut rows = Vec::new();
    let mut reads = Vec::new();
    let mut labels = Vec::new();
    for (pass, plans) in passes.iter().zip(plans) {
        let target = match pass.target {
            PassTarget::Color(name, _) | PassTarget::Linear(name, _) => names.loan(name),
            _ => 0,
        };
        rows.extend([target, pass.clear_color.is_some().into(), has_draws(plans).into(),
                     u32::try_from(pass.reads.len()).unwrap()]);
        for &name in pass.reads {
            reads.push(names.loan(name));
            labels.push(name);
        }
    }
    let progress = k::rc_plan_colours(&rows, &reads, 0).unwrap();
    match progress.status {
        0 => (),
        1 => crate::refusal::pass_reads_missing(
            passes[progress.completed as usize].name, labels[progress.detail as usize]),
        2 => panic!("frame target allocation failed"),
        _ => unreachable!(),
    }
}

// Intern the Rust string loans for this invocation only. The first
// two spellings are reserved even when no such target is declared.
#[derive(Default)]
struct Names(Vec<&'static str>);

impl Names {
    fn loan(&mut self, s: &'static str) -> u32 {
        match s {
            "color" => 1,
            "depth" => 2,
            _ => {
                let index = self.0.iter().position(|&n| n == s).unwrap_or_else(|| {
                    self.0.push(s);
                    self.0.len() - 1
                });
                u32::try_from(index).unwrap().checked_add(3).unwrap()
            }
        }
    }
}
