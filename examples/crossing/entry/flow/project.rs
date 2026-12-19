//! @ref LLP 0049.017.013.001#revised-plan-comparison
//! Trusted extraction for the shadow trial. Keep every ANF temporary.
//! A shared continuation has one identity even with two predecessors.
use laser_ir::{IrFunction, IrStmt, LocalId, PureExpr, ScalarTy, Ty};
use laser_syntax::{BinOp, ParamMode};
use std::collections::BTreeSet;
const U: Ty = Ty::Scalar(ScalarTy::U32);
const V: Ty = Ty::Slice {
    elem: ScalarTy::U32,
    writable: true,
};

struct Graph<'a> {
    f: &'a IrFunction,
    nodes: Vec<String>,
    imports: BTreeSet<String>,
}

impl Graph<'_> {
    fn word(&self, id: LocalId) -> String {
        let l = &self.f.locals[id.0 as usize];
        assert_eq!(l.ty, U);
        if l.is_temp {
            format!("t{}", id.0)
        } else {
            l.name.clone()
        }
    }

    fn region(&self, id: LocalId) -> String {
        let l = &self.f.locals[id.0 as usize];
        assert!(self.f.params.contains(&id) && l.ty == V && l.mode == ParamMode::InOut);
        l.name.clone()
    }

    fn code(&mut self, body: &[IrStmt], mut next: Option<usize>, depth: usize) -> Option<usize> {
        assert!(depth <= 32, "branch depth");
        for s in body.iter().rev() {
            let row = match s {
                IrStmt::Return {
                    value: Some(PureExpr::Local(id, U, _)),
                    ..
                } => format!("return {}", self.word(*id)),
                IrStmt::Let {
                    dst,
                    value: PureExpr::Local(id, U, _),
                    ..
                }
                | IrStmt::Assign {
                    dst,
                    value: PureExpr::Local(id, U, _),
                    ..
                } => format!(
                    "copy {} {} {}",
                    self.word(*dst),
                    self.word(*id),
                    next.unwrap()
                ),
                IrStmt::BuiltinCall {
                    dst: Some(dst),
                    name,
                    args,
                    on_err_drops,
                    ..
                } if on_err_drops.is_empty() => {
                    let op = name
                        .strip_prefix("__modcall_")
                        .expect("direct imported call");
                    assert!(self.imports.contains(op));
                    let [
                        (ParamMode::InOut, PureExpr::Local(id, V, _)),
                        (ParamMode::In, PureExpr::Local(a, U, _)),
                    ] = args.as_slice()
                    else {
                        panic!("call ABI")
                    };
                    format!(
                        "call {} {op} {} {} {}",
                        self.word(*dst),
                        self.region(*id),
                        self.word(*a),
                        next.unwrap()
                    )
                }
                IrStmt::If {
                    cond: PureExpr::Binary { op, lhs, rhs, .. },
                    then_body,
                    else_body,
                    ..
                } => {
                    let (PureExpr::Local(id, U, _), PureExpr::Int(0, U, _)) =
                        (lhs.as_ref(), rhs.as_ref())
                    else {
                        panic!("word test")
                    };
                    let a = self.code(then_body, next, depth + 1).unwrap();
                    let b = self.code(else_body, next, depth + 1).unwrap();
                    let (z, n) = match op {
                        BinOp::Eq => (a, b),
                        BinOp::Ne => (b, a),
                        _ => panic!("zero test"),
                    };
                    format!("branch {} {z} {n}", self.word(*id))
                }
                _ => panic!("outside the checked caller subset"),
            };
            assert!(self.nodes.len() < 512, "caller size");
            next = Some(self.nodes.len());
            self.nodes.push(row);
        }
        next
    }
}

fn main() {
    let file = std::env::args().nth(1).unwrap();
    let path = std::path::Path::new(&file);
    let (p, alts) = laser_ir::load_k_selection(path).unwrap();
    assert!(p.diagnostics.is_empty() && p.modules.iter().all(|m| !m.has_errors()));
    assert!(alts.values().all(Vec::is_empty));
    let name = path.file_stem().unwrap().to_str().unwrap();
    let m = p.modules.iter().find(|m| m.name == name).unwrap();
    let [f] = m.functions.as_slice() else {
        panic!("one caller")
    };
    assert!(
        f.is_pub
            && f.name == name
            && f.ret_ty == U
            && f.certify.no_alloc
            && f.facets.no_gc
            && f.facets.fuel
            && !f.facets.raw
            && f.facets.fail_sum.is_none()
            && f.requires.is_empty()
            && f.ensures.is_empty()
            && f.validated.is_empty()
            && m.externs.is_empty()
            && m.imported_roms.is_empty()
    );
    let mut imports = BTreeSet::new();
    for item in &m.imported_fns {
        assert!(item.module == item.name && imports.insert(item.name.clone()));
        let [
            (_, ParamMode::InOut, V, false),
            (_, ParamMode::In, U, false),
        ] = item.params.as_slice()
        else {
            panic!("leaf signature")
        };
        assert!(item.ret_ty == U && item.requires.is_empty() && item.ensures.is_empty());
        let module = p.modules.iter().find(|x| x.name == item.module).unwrap();
        let [leaf] = module.functions.as_slice() else {
            panic!("one function per leaf")
        };
        assert!(leaf.name == item.name && leaf.export_abi && module.imported_fns.is_empty());
    }
    assert_eq!(imports.len() + 1, p.modules.len());
    let mut graph = Graph {
        f,
        nodes: vec![],
        imports,
    };
    let mut names = BTreeSet::new();
    for l in &f.locals {
        let key = if l.ty == V {
            graph.region(l.id)
        } else {
            graph.word(l.id)
        };
        assert!(names.insert(key), "ambiguous local");
    }
    for id in &f.params {
        let l = &f.locals[id.0 as usize];
        let mode = match (l.ty, l.mode) {
            (V, ParamMode::InOut) => "region",
            (U, ParamMode::In) => "word",
            _ => panic!("caller argument"),
        };
        println!("{mode} {}", l.name);
    }
    for name in &graph.imports {
        println!("leaf {name}");
    }
    let root = graph.code(&f.body, None, 0).unwrap();
    assert_eq!(root + 1, graph.nodes.len());
    for (pc, s) in graph.nodes.iter().enumerate() {
        println!("{pc} {s}");
    }
}
