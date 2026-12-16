fn motion_phase(inputs: [bool; 6], result: Option<bool>) -> u32 {
    let [app, parsed, packages, merged, params, theme] = inputs;
    cl_ffi::cl_motion_design(
        app,
        parsed,
        packages,
        merged,
        params,
        theme,
        result.is_some(),
        result.unwrap_or(false),
    )
    .unwrap()
}

#[derive(Default)]
struct MotionTree {
    tree: Vec<u32>,
    pending: Vec<Option<(Span, Vec<String>)>>,
}
impl MotionTree {
    fn enter(&mut self, parent: u32) -> u32 {
        let id = self.pending.len().try_into().unwrap();
        self.tree.extend([parent, 0, 0]);
        self.pending.push(None);
        id
    }
    fn site(&mut self, id: u32, span: Span, named: Vec<String>) {
        self.pending[id as usize] = Some((span, named));
        self.tree[3 * id as usize + 2] = 1;
    }
    fn publish(mut self, sites: &mut Named) {
        let mut order = vec![0; self.pending.len()];
        let n = cl_ffi::cl_motion_order(&self.tree, &mut order).unwrap();
        for &id in &order[..n as usize] {
            sites.push(self.pending[id as usize].take().unwrap());
        }
    }
}
fn rewrite(e: &mut Expr, tokens: &[(String, String)], sites: &mut Named) {
    let mut job = MotionTree::default();
    motion_visit(e, tokens, &mut job, u32::MAX);
    job.publish(sites);
}
fn motion_visit(e: &mut Expr, tokens: &[(String, String)], job: &mut MotionTree, parent: u32) {
    let id = job.enter(parent);
    match e {
        Expr::Str(s, span) => {
            if let Some((next, named)) = text(s, tokens, (false, false), &mut None) {
                *s = next;
                job.site(id, *span, named);
            }
        }
        Expr::Template(parts, span) => template(parts, *span, tokens, job, id),
        Expr::Ternary(_, a, b, _)
        | Expr::Match {
            some: a, none: b, ..
        }
        | Expr::Let {
            value: a, body: b, ..
        }
        | Expr::Binary(contract_syntax::BinOp::Add, a, b, _) => {
            motion_visit(a, tokens, job, id);
            motion_visit(b, tokens, job, id);
        }
        _ => {}
    }
}
