use super::first_free;
use crate::{
    cp::{ask, k, text},
    cp_input as input, infer, ComponentTypes, Sink, Ty, TypeError, Types,
};
use contract_syntax::Component;
pub(super) struct Dependencies {
    reads: Vec<Vec<usize>>,
    order: Vec<usize>,
    cyclic: Vec<bool>,
}
fn words(data: &[u8]) -> impl Iterator<Item = usize> + '_ {
    data.chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
}
impl Dependencies {
    pub(super) fn new(c: &Component) -> Self {
        let x = input::dependencies(c, first_free);
        let bytes = ask(
            k::ct_components_dependencies,
            &x.p,
            x.a.as_bytes(),
            "",
            "",
            &[],
        )
        .1;
        let mut fields = words(&bytes);
        let (mut reads, mut order, mut cyclic) = (vec![], vec![], vec![]);
        for _ in &c.derives {
            order.push(fields.next().unwrap());
            let mut row = vec![];
            loop {
                let n = fields.next().unwrap();
                if n < 2 {
                    cyclic.push(n != 0);
                    break;
                }
                row.push(n - 2);
            }
            reads.push(row)
        }
        Self {
            reads,
            order,
            cyclic,
        }
    }
    pub(super) fn settle(&self, c: &Component, ct: &mut ComponentTypes, types: &Types) {
        let mut scope = types.component_scope(c, ct);
        let step = |p: &[u32]| text(k::ct_components_settle, p, "", "", "", "").0;
        let (mut round, mut changed) = (0, 0);
        while step(&[0, c.derives.len() as u32, round, changed]) != 0 {
            round += 1;
            changed = 0;
            for &i in &self.order {
                let r = infer(&c.derives[i].expr, &scope, &types.shapes);
                let patch = step(&[
                    1,
                    c.props.len() as u32,
                    c.injects.len() as u32,
                    c.states.len() as u32,
                    i as u32,
                    r.is_ok() as u32,
                    (r.as_ref().ok() == Some(&ct.derives[i])) as u32,
                ]);
                if patch != 0 {
                    let ty = r.unwrap();
                    scope.retype((patch - 1) as usize, ty.clone());
                    ct.derives[i] = ty;
                    changed = 1
                }
            }
        }
    }
    pub(super) fn check(
        &self,
        c: &Component,
        ct: &mut ComponentTypes,
        types: &Types,
        sink: &mut Sink,
    ) {
        let scope = types.component_scope(c, ct);
        let results = c
            .derives
            .iter()
            .map(|d| infer(&d.expr, &scope, &types.shapes))
            .collect::<Vec<_>>();
        let p = input::strict(
            c,
            &scope,
            first_free,
            &self.order,
            &self.reads,
            &self.cyclic,
            &results,
        );
        let bytes = ask(k::ct_components_strict, &p, &[], "", "", &[]).1;
        for command in words(&bytes) {
            let i = command / 8;
            let d = &c.derives[i];
            match command % 8 {
                1 => ct.derives[i] = results[i].as_ref().unwrap().clone(),
                2 => sink.push(results[i].as_ref().unwrap_err().clone()),
                4 => (),
                op @ (3 | 5) => {
                    let (literal, site) = if op == 3 {
                        (3, d.span)
                    } else {
                        let t = input::Literals::new(&d.expr, &scope, &types.shapes);
                        let n = text(k::ct_components_literal, &t.p, "", "", "", "").0;
                        if n == 0 {
                            (0, d.span)
                        } else {
                            ((n - 1) % 2 + 1, t.spans[((n - 1) / 2) as usize])
                        }
                    };
                    let (code, message) = text(
                        k::ct_components_derive_error,
                        &[literal],
                        &d.name,
                        "",
                        "",
                        "",
                    );
                    let id = match code {
                        1 => "type-derive-cycle",
                        2 | 3 => "type-cannot-infer",
                        _ => unreachable!(),
                    };
                    sink.push(TypeError {
                        id,
                        message,
                        span: if code == 3 { site } else { d.span },
                    })
                }
                _ => unreachable!(),
            }
        }
    }
}
