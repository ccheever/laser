// The mixed checker still owns Ty and Expr. Expose the borrowed
// children on demand without flattening a tree or cloning any names.
impl Ty {
    /// Whether the value is an ordinary string or a finite string vocabulary.
    pub fn is_string(&self) -> bool {
        ct_ffi::ffi::ct_value_string(ag::tag(self)).unwrap() == 1
    }
    /// Whether every nested type has been inferred.
    pub fn is_complete(&self) -> bool {
        value_walk(self, 0, |t| {
            let children: &[Ty] = match t {
                Ty::Option(x) | Ty::List(x) | Ty::BoundedList(x, _) => {
                    std::slice::from_ref(x.as_ref())
                }
                Ty::Action(ps) => ps.as_deref().unwrap_or_default(),
                _ => &[],
            };
            (ag::tag(t), children)
        })
    }
}

fn value_walk<T>(root: &T, mode: u32, row: fn(&T) -> (u32, &[T])) -> bool {
    let mut siblings = Vec::new();
    let mut current = root;
    let mut state = 3;
    loop {
        let (tag, children) = row(current);
        state = ct_ffi::ffi::ct_value_walk(mode, state, tag, children.len().try_into().unwrap())
            .unwrap();
        match state {
            0 => panic!("invalid checker row"),
            1 => return true,
            2 => return false,
            _ => {}
        }
        current = if let Some((first, rest)) = children.split_first() {
            siblings.extend(rest.iter().rev());
            first
        } else {
            siblings.pop().expect("pending child")
        };
    }
}

fn value_error(kind: u32, t: &Ty, other: &str) -> String {
    let text = t.to_string();
    let mut data = vec![0; text.len() + other.len() + 192];
    let n =
        ct_ffi::ffi::ct_value_error(kind, text.as_bytes(), other.as_bytes(), &mut data).unwrap();
    assert!(n > 0 && n as usize <= data.len());
    data.truncate(n as usize);
    String::from_utf8(data).unwrap()
}

pub(crate) fn source_argument(
    arg: &Expr,
    source: &str,
    scope: &Scope,
    shapes: &Shapes,
) -> Result<Ty, TypeError> {
    let t = infer(arg, scope, shapes)?;
    if t.is_complete()
        || value_walk(arg, 1, |e| match e {
            Expr::None(_) => (1, &[]),
            Expr::Some(x, _) => (2, std::slice::from_ref(x.as_ref())),
            Expr::List(items, _) => (3, items.as_slice()),
            _ => (0, &[]),
        })
    {
        return Ok(t);
    }
    err("type-cannot-infer", value_error(1, &t, source), arg.span())
}

/// Check an argument against the declared prop type.
pub fn ascribe(
    t: &Ty,
    expr: &Expr,
    declared: &TypeExpr,
    shapes: &Shapes,
    span: Span,
    scope: &Scope,
) -> Result<Ty, TypeError> {
    let declared = shapes.resolve(declared)?;
    match fits(&declared, t, expr, scope, shapes) {
        Some(t) => Ok(t),
        None => err("type-prop", value_error(2, t, &declared.to_string()), span),
    }
}

pub(crate) fn fits(
    declared: &Ty,
    t: &Ty,
    expr: &Expr,
    scope: &Scope,
    shapes: &Shapes,
) -> Option<Ty> {
    let accepted = checks::accepts_expr(declared, expr, t, scope, shapes);
    let vocabulary = accepted && declared.contains_enum();
    let maximum = accepted && !vocabulary && declared.contains_list_maximum();
    match ct_ffi::ffi::ct_value_fit(accepted as u32, vocabulary as u32, maximum as u32).unwrap() {
        1 => None,
        2 => Some(declared.clone()),
        3 => Some(declared.unify(t).expect("accepted types unify")),
        _ => panic!("invalid K fit reply"),
    }
}
