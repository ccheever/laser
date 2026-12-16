use contract_syntax::{Expr, IdCarrier};
use contract_types::{Ref, Scope, Shapes, Ty, TypeError};
const NONE: u32 = u32::MAX;
fn index(n: usize) -> u32 {
    n.try_into().unwrap()
}

#[derive(Default)]
struct Loan<'a> {
    text: Vec<u8>,
    frames: Vec<u32>,
    rows: Vec<u32>,
    tape: Vec<u32>,
    items: Vec<u32>,
    values: Vec<&'a Ty>,
}
impl<'a> Loan<'a> {
    fn word(&mut self, s: &str) -> u32 {
        let at = index(self.text.len());
        self.text.extend(index(s.len()).to_le_bytes());
        self.text.extend(s.as_bytes());
        at
    }
    // Project in postorder without assigning semantic type IDs.
    fn ty(&mut self, t: &'a Ty) -> u32 {
        let mut todo = vec![(t, false)];
        let mut children = Vec::new();
        while let Some((t, ready)) = todo.pop() {
            if !ready {
                todo.push((t, true));
                match t {
                    Ty::Option(x) | Ty::List(x) | Ty::BoundedList(x, _) => todo.push((x, false)),
                    Ty::Action(Some(params)) => {
                        todo.extend(params.iter().rev().map(|x| (x, false)))
                    }
                    _ => {}
                }
                continue;
            }
            let start = index(self.items.len());
            let (first, aux) = match t {
                Ty::Enum(v) => {
                    for s in v {
                        let id = self.word(s);
                        self.items.push(id);
                    }
                    (0, 0)
                }
                Ty::Id(s, c) => (self.word(s), u32::from(*c == IdCarrier::Number)),
                Ty::Record(s) | Ty::TaggedEnum(s) => (self.word(s), 0),
                Ty::Option(_) | Ty::List(_) => (children.pop().unwrap(), 0),
                Ty::BoundedList(_, n) => (children.pop().unwrap(), *n),
                Ty::Action(None) => (NONE, 0),
                Ty::Action(Some(v)) => {
                    self.items
                        .extend(children.drain(children.len() - v.len()..));
                    (0, 0)
                }
                _ => (0, 0),
            };
            children.push(index(self.values.len()));
            self.values.push(t);
            self.tape.extend([
                crate::message_input::tag(t),
                first,
                aux,
                start,
                index(self.items.len()) - start,
            ]);
        }
        children.pop().unwrap()
    }
}
pub(crate) struct Resolution<'a> {
    pub kind: u32,
    pub index: u32,
    pub ty: &'a Ty,
    pub inner: Option<&'a Ty>,
}

pub(crate) fn resolve<'a>(
    scope: &'a Scope,
    name: Option<&str>,
    checked: Option<Result<&'a Ty, ()>>,
) -> Option<Resolution<'a>> {
    let mut loan = Loan::default();
    let component = if scope.component().is_empty() {
        NONE
    } else {
        loan.word(scope.component())
    };
    let name = name.map_or(NONE, |n| loan.word(n));
    for (region, names) in scope.attribute_frames() {
        loan.frames.extend([u32::from(region), index(names.len())]);
        for (n, r, t) in names {
            let (kind, i) = match *r {
                Ref::Slot(i) => (0, i),
                Ref::Derive(i) => (1, i),
                Ref::Resource(i) => (2, i),
                Ref::Mutation(i) => (3, i),
                Ref::Action(i) => (4, i),
                Ref::Prop(i) => (5, i),
                Ref::Param(i) => (6, i),
                Ref::Item(i) => (7, i),
                Ref::Index(i) => (8, i),
                Ref::Bound(i) => (9, i),
                Ref::Local(i) => (10, i),
            };
            let id = loan.word(n);
            let ty = loan.ty(t);
            loan.rows.extend([id, kind, i, ty]);
        }
    }
    let check = match checked {
        Some(Ok(ty)) => loan.ty(ty),
        Some(Err(())) => NONE - 1,
        None => NONE,
    };
    let mut out = [NONE; 4];
    let mut edges = vec![0; loan.items.len()];
    let mut bindings = vec![0; loan.rows.len()];
    let mut pairs = vec![0; 4 + loan.rows.len() / 2];
    let id = cl_ffi::cl_attributes_scope(
        component,
        name,
        check,
        &loan.text,
        &loan.frames,
        &mut loan.rows,
        &mut loan.tape,
        &mut loan.items,
        &mut vec![0; 3 + 4 * loan.values.len()],
        &mut edges,
        &mut vec![0; 11 + 2 * loan.frames.len()],
        &mut bindings,
        &mut pairs,
        &mut out,
    )
    .unwrap();
    assert_ne!(id, NONE - 2, "invalid checked scope");
    if id == NONE - 1 {
        assert!(matches!(checked, Some(Err(()))));
        return None;
    }
    if id == NONE {
        assert!(checked.is_none());
        return None;
    }
    let ty = loan.values[id as usize];
    assert_eq!(crate::message_input::tag(ty), out[2]);
    Some(Resolution {
        kind: out[0],
        index: out[1],
        ty,
        inner: (out[3] != NONE).then(|| loan.values[out[3] as usize]),
    })
}

pub(crate) fn infer(expr: &Expr, scope: &Scope, shapes: &Shapes) -> Result<Ty, TypeError> {
    // A windowed collection read also requires the checker's placement
    // diagnostic. It cannot be reduced to the lexical binding alone.
    let name = match expr {
        Expr::Ident(n, s) if !shapes.attribute_collection_read(s) => Some(n.as_str()),
        _ => None,
    };
    if let Some(value) = resolve(scope, name, None) {
        shapes.bounded(value.ty, expr.span())?;
        return Ok(value.ty.clone());
    }
    match contract_types::infer(expr, scope, shapes) {
        Ok(ty) => Ok(resolve(scope, name, Some(Ok(&ty))).unwrap().ty.clone()),
        Err(error) => {
            assert!(resolve(scope, name, Some(Err(()))).is_none());
            Err(error)
        }
    }
}
