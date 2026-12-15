use crate::{LowerError, Lowerer};
use contract_syntax::{Expr, IdCarrier, Span};
use contract_types::{Scope, Shapes, Ty};
use exact_plan::SurfacesId;

impl SurfaceType {
    fn unpack<'a>(
        rows: &mut impl Iterator<Item = &'a [u32]>,
        types: &[Ty],
        names: &[String],
    ) -> (u32, Self) {
        let r = rows.next().unwrap();
        let value = match r[0] {
            0 => Self::Number,
            1 => Self::String,
            2 => {
                let Ty::Enum(w) = &types[r[1] as usize] else {
                    unreachable!()
                };
                Self::Enum(w.clone())
            }
            3 => Self::Bool,
            4 => Self::Unit,
            5 => Self::Option,
            6 => Self::List(Box::new(Self::unpack(rows, types, names).1)),
            7 => Self::Record(
                (0..r[3])
                    .map(|_| {
                        let (name, v) = Self::unpack(rows, types, names);
                        (names[name as usize].clone(), v)
                    })
                    .collect(),
            ),
            8 => Self::NestedRecord,
            9 => Self::NestedList,
            10 => Self::Action,
            11 => Self::Unknown,
            _ => unreachable!(),
        };
        (r[2], value)
    }
    fn checked(args: &[Ty], shapes: &Shapes) -> Vec<Self> {
        let mut types = args.to_vec();
        let mut names = vec![];
        let roots: Vec<_> = (0..crate::pack::count(args.len())).collect();
        let (mut rows, mut edges) = (vec![], vec![]);
        let mut i = 0;
        while i < types.len() {
            let ty = &types[i];
            let carrier = matches!(ty, Ty::Id(_, IdCarrier::Number)) as u32;
            let fields = match ty {
                Ty::List(t) | Ty::BoundedList(t, _) => vec![(String::new(), t.as_ref().clone())],
                Ty::TaggedEnum(n) => shapes.enum_record_fields(n).unwrap_or_default(),
                Ty::Record(n) => shapes.map.get(n).cloned().unwrap_or_default(),
                _ => vec![],
            };
            rows.extend([
                crate::pack::ty(ty),
                carrier,
                crate::pack::count(edges.len()) / 2,
                crate::pack::count(fields.len()),
            ]);
            for (name, t) in fields {
                let id = types.iter().position(|v| *v == t).unwrap_or_else(|| {
                    types.push(t);
                    types.len() - 1
                });
                edges.extend([crate::pack::count(names.len()), crate::pack::count(id)]);
                names.push(name);
            }
            i += 1;
        }
        let max = rows
            .chunks_exact(4)
            .map(|r| r[3] as usize)
            .max()
            .unwrap_or(0);
        let mut dst = vec![0; 4 * args.len() * (2 + max)];
        let n = cl_ffi::cl_sources_signature(&rows, &edges, &roots, &mut dst).unwrap();
        let mut stream = dst[..n as usize].chunks_exact(4);
        let result = roots
            .iter()
            .map(|_| Self::unpack(&mut stream, &types, &names).1)
            .collect();
        assert_eq!(stream.len(), 0);
        result
    }
}
impl Lowerer<'_> {
    pub(crate) fn surface(
        &mut self,
        value: &Expr,
        scope: &Scope,
        locals: u16,
        span: Span,
        instance: Option<u32>,
    ) -> Result<SurfacesId, LowerError> {
        let (form, name, args): (u32, &str, &[Expr]) = match value {
            Expr::Ident(n, _) => (0, n, &[]),
            Expr::Call(n, a, _) => (1, n, a),
            _ => (2, "", &[]),
        };
        let capture = self
            .sites
            .as_ref()
            .is_some_and(|s| s.surface_signatures.is_some());
        let checked = instance.and_then(|i| self.types.components[0].surface_arguments(i, span));
        match cl_ffi::cl_surface(
            form,
            crate::pack::count(args.len()),
            capture,
            instance.is_some(),
            checked.map_or(u32::MAX, |c| crate::pack::count(c.len())),
        )
        .unwrap()
        {
            reason @ (1 | 2) => {
                let mut dst = vec![0; 128 + name.len()];
                let n =
                    cl_ffi::cl_sources_surface_message(reason, name.as_bytes(), &mut dst).unwrap();
                return crate::err(
                    if reason == 1 {
                        "lower-surface"
                    } else {
                        "lower-surface-signature"
                    },
                    std::str::from_utf8(&dst[..n as usize]).unwrap(),
                    span,
                );
            }
            0 => (),
            _ => unreachable!(),
        }
        let signature = capture.then(|| SurfaceType::checked(checked.unwrap(), &self.types.shapes));
        let mut codes = Vec::new();
        for arg in args {
            let (n, v) = match arg {
                Expr::NamedArg(n, v, _) => (n.as_str(), v.as_ref()),
                _ => ("", arg),
            };
            codes.push((n, self.expr_code(v, scope, locals)?));
        }
        let id = self.b.surface(name, &codes);
        if let Some(sig) = signature {
            self.sites
                .as_mut()
                .unwrap()
                .surface_signatures
                .as_mut()
                .unwrap()
                .insert(id.0, sig);
        }
        Ok(id)
    }
}
