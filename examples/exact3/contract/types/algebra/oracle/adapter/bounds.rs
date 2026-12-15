use crate::ag::{ask, k, tag};
use crate::{Shapes, Ty, TypeError};
use contract_syntax::{Span, TypeExpr};
use std::collections::BTreeMap;

fn chain(mut t: &Ty) -> (Vec<&Ty>, &Ty) {
    let mut a = vec![];
    while let Ty::List(x) | Ty::Option(x) | Ty::BoundedList(x, _) = t {
        a.push(t);
        t = x;
    }
    (a, t)
}
fn named(t: &Ty) -> Option<&str> {
    match t {
        Ty::Record(n) | Ty::TaggedEnum(n) => Some(n),
        _ => None,
    }
}
impl Shapes {
    pub(crate) fn resolve_unbounded(&self, mut t: &TypeExpr) -> Result<Ty, TypeError> {
        let mut p = vec![0, 0, 0];
        let mut limits = vec![];
        let (form, name) = loop {
            match t {
                TypeExpr::Option(x, _) => {
                    p.push(7);
                    t = x;
                }
                TypeExpr::List(x, _) => {
                    p.push(8);
                    t = x;
                }
                TypeExpr::BoundedList(x, n, _) => {
                    p.push(9);
                    limits.push(n.get());
                    t = x;
                }
                TypeExpr::Named(n, _) => break (13, n.as_str()),
                TypeExpr::Enum(..) => break (0, ""),
                TypeExpr::Id(..) => break (1, ""),
                TypeExpr::Action(None, _) => break (11, "action"),
                TypeExpr::Action(Some(_), _) => break (14, ""),
                TypeExpr::Infer(_) => break (12, ""),
            }
        };
        p[0] = form;
        p[1] = self.map.contains_key(name) as u32;
        p[2] = self.tagged_enums.contains_key(name) as u32;
        let (code, ops) = ask(k::ct_ag_resolve, &p, name, "", "", "");
        let mut ty = match (code, t) {
            (0, TypeExpr::Enum(v, _)) => Ty::Enum(v.clone()),
            (1, TypeExpr::Id(s, c, _)) => Ty::Id(s.clone(), *c),
            (2, _) => Ty::TaggedEnum(name.into()),
            (3, _) => Ty::Number,
            (4, _) => Ty::String,
            (5, _) => Ty::Bool,
            (6, _) => Ty::Unit,
            (10, _) => Ty::Record(name.into()),
            (11, _) => Ty::Action(None),
            (14, TypeExpr::Action(Some(ps), _)) => self.resolve_action_ty(ps)?,
            (15, _) => return Err(self.unknown_type(name, t.span())),
            (16, _) => {
                return Err(TypeError {
                    id: "type-inferred-shape",
                    message: ops,
                    span: t.span(),
                })
            }
            _ => unreachable!(),
        };
        for op in ops.bytes() {
            ty = match op {
                7 => Ty::Option(Box::new(ty)),
                8 => Ty::List(Box::new(ty)),
                9 => Ty::BoundedList(Box::new(ty), limits.pop().unwrap()),
                _ => unreachable!(),
            };
        }
        Ok(ty)
    }
    fn query_depth<'a>(&self, t: &'a Ty, mode: u32) -> (Vec<u32>, Vec<&'a Ty>) {
        let (mut nodes, leaf) = chain(t);
        let known = named(leaf).and_then(|s| self.depths.get(s));
        let mut p = vec![
            mode,
            tag(leaf),
            known.is_some() as u32,
            known.copied().unwrap_or(0),
        ];
        p.extend(nodes.iter().map(|x| tag(x)));
        nodes.push(leaf);
        (p, nodes)
    }
    /// Nesting depth of the values admitted by this type.
    pub fn depth(&self, t: &Ty) -> u32 {
        let (p, _) = self.query_depth(t, 0);
        (k::ct_ag_depth(&p, b"", b"", b"", b"", &mut []).unwrap() >> 32) as u32
    }
    /// Check nested options and the maximum depth in source order.
    pub fn bounded(&self, t: &Ty, span: Span) -> Result<(), TypeError> {
        let (mut p, nodes) = self.query_depth(t, 1);
        let status = k::ct_ag_depth(&p, b"", b"", b"", b"", &mut []).unwrap() >> 32;
        if status == 0 {
            return Ok(());
        }
        let inner = if status == 1 {
            String::new()
        } else {
            nodes[status as usize].to_string()
        };
        p[0] = 2;
        let (code, message) = ask(k::ct_ag_depth, &p, &t.to_string(), &inner, "", "");
        let id = match code {
            1 => "type-option-option",
            2 => "type-too-deep",
            _ => unreachable!(),
        };
        Err(TypeError { id, message, span })
    }
    pub(crate) fn measure_shapes(&mut self) {
        let mut fields: BTreeMap<&str, Vec<&Ty>> = BTreeMap::new();
        for (n, fs) in &self.map {
            fields.insert(n, fs.iter().map(|f| &f.1).collect());
        }
        for (n, variants) in &self.tagged_enums {
            fields.insert(
                n,
                variants.iter().flat_map(|v| &v.1).map(|f| &f.1).collect(),
            );
        }
        let mut refs = vec![];
        for row in fields.values() {
            for t in row {
                if let Some(name) = named(chain(t).1) {
                    refs.push(name);
                }
            }
        }
        for n in refs {
            fields.entry(n).or_default();
        }
        let ids: BTreeMap<_, _> = fields
            .keys()
            .copied()
            .enumerate()
            .map(|(i, n)| (n, i as u32))
            .collect();
        let mut p = vec![0; fields.len() + 2];
        p[0] = ids.len() as u32;
        p[1] = p.len() as u32;
        for (i, row) in fields.values().enumerate() {
            for t in row {
                let (nodes, leaf) = chain(t);
                p.extend([nodes.len() as u32, named(leaf).map_or(u32::MAX, |n| ids[n])]);
            }
            p[i + 2] = p.len() as u32;
        }
        let mut z = vec![0; 4 * ids.len()];
        assert_eq!(k::ct_ag_measure(&p, &mut z).unwrap(), 0);
        self.depths = ids.keys().zip(z).map(|(s, d)| (s.to_string(), d)).collect();
    }
}
