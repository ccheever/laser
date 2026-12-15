use crate::{checks, err, infer, Scope, Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
use ct_ffi::records::ffi as k;
use std::sync::Arc;
#[path = "rec_wire.rs"]
mod wire;
use wire::n;

#[derive(Debug, Default)]
pub(crate) struct ShapeFieldIndexes {
    data: Vec<u8>,
    rows: Vec<u32>,
    loans: Vec<Arc<Index>>,
}
#[derive(Debug)]
struct Index {
    data: Vec<u8>,
    w: Vec<u32>,
}
fn work(_steps: u32) {
    #[cfg(test)]
    count_field_work(_steps as usize);
}
fn index(s: &Shapes, shape: &str, fields: &[(String, Ty)]) -> Arc<Index> {
    let mut guard = s.field_indexes.lock().ok();
    let mut at = 0;
    if let Some(g) = guard.as_ref() {
        let word =
            k::ct_records_cache(shape.as_bytes(), n(fields.len()), &g.data, &g.rows).unwrap();
        at = word as u32 as usize;
        if word >> 32 == 0 {
            return Arc::clone(&g.loans[at]);
        }
        assert_eq!(word >> 32, 1);
    }
    let (data, entries) = wire::fields(fields);
    let mut w = vec![0; ct_ffi::frame::ffi::ct_frame_space(n(fields.len())).unwrap() as usize];
    let word = k::ct_records_index(&mut w, &data, &entries).unwrap();
    assert_eq!(word >> 32, 0);
    work(word as u32);
    let loan = Arc::new(Index { data, w });
    if let Some(g) = guard.as_mut() {
        if at == g.loans.len() {
            let range = wire::range(&mut g.data, shape.as_bytes());
            g.rows.extend(range);
            g.rows.push(n(fields.len()));
            g.loans.push(Arc::clone(&loan));
        } else {
            g.rows[at * 3 + 2] = n(fields.len());
            g.loans[at] = Arc::clone(&loan);
        }
    }
    loan
}
pub(crate) fn field<'a>(shapes: &'a Shapes, shape: &str, name: &str) -> Option<(usize, &'a Ty)> {
    let f = shapes.map.get(shape)?;
    let loan = index(shapes, shape, f);
    let word = k::ct_records_field(&loan.w, &loan.data, name.as_bytes()).unwrap();
    work((word >> 32) as u32);
    let at = word as u32 as usize;
    assert_ne!(at, u32::MAX as usize - 1);
    f.get(at).map(|(_, t)| (at, t))
}
/// Whether a call resolves to a buildable record.
pub fn is_record_call(name: &str, shapes: &Shapes) -> bool {
    let (d, f) = wire::membership(shapes, name);
    k::ct_records_is_record_call(name.as_bytes(), d, f).unwrap()
}
/// The positional base, if present.
pub fn base(args: &[Expr]) -> Option<&Expr> {
    let named = matches!(args.first(), Some(Expr::NamedArg(..)));
    k::ct_records_base(n(args.len()), named as u32)
        .unwrap()
        .then(|| &args[0])
}
#[derive(Debug, Default)]
pub(crate) struct RecordUpdateShapes {
    rows: Vec<u32>,
    data: Vec<u8>,
}
impl Shapes {
    /// Read the nominal result stored at an update expression.
    pub fn record_update_shape(&self, span: Span) -> Option<String> {
        let g = self.record_updates.lock().ok()?;
        let i = k::ct_shapes_record_update_shape(&g.rows, &wire::key(span)).unwrap();
        if i == u32::MAX {
            return None;
        }
        let p = i as usize * 6;
        let at = g.rows[p + 4] as usize;
        Some(String::from_utf8(g.data[at..][..g.rows[p + 5] as usize].to_vec()).unwrap())
    }
}
fn message(mut bytes: Vec<u8>, len: u32) -> String {
    bytes.truncate(len as usize);
    String::from_utf8(bytes).unwrap()
}
pub(crate) fn infer_record_update(
    base: &Expr,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    s: &Shapes,
) -> Result<Ty, TypeError> {
    let t = infer(base, scope, s)?;
    let shape = wire::name(&t);
    let (d, f) = wire::membership(s, shape);
    let display = t.to_string();
    {
        let mut scratch = RecordUpdateShapes::default();
        let mut lock = s.record_updates.lock().ok();
        let g = lock.as_deref_mut().unwrap_or(&mut scratch);
        let coords = wire::key(span);
        let mut dst = vec![0; 192 + shape.len() + display.len() + g.data.len()];
        let code = k::ct_records_update(
            wire::tag(&t),
            d,
            f,
            shape.as_bytes(),
            display.as_bytes(),
            &g.data,
            &g.rows,
            &coords,
            &mut dst,
        )
        .unwrap();
        match code >> 32 {
            0 => (),
            1 => return Ok(Ty::Unknown),
            2..=4 => {
                return err(
                    "type-record-base",
                    message(dst, code as u32),
                    if code >> 32 == 4 { span } else { base.span() },
                )
            }
            5 => {
                g.rows.extend(coords);
                g.rows.extend(wire::range(&mut g.data, shape.as_bytes()));
            }
            _ => panic!("invalid record update"),
        }
    }
    drive(shape, args, span, scope, s, 5, "")
}
pub(crate) fn infer_record(
    shape: &str,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    s: &Shapes,
) -> Result<Ty, TypeError> {
    infer_fields(shape, args, span, scope, s, Fields::Record)
}
pub(crate) fn infer_fields(
    shape: &str,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    s: &Shapes,
    mode: Fields<'_>,
) -> Result<Ty, TypeError> {
    let (kind, key) = match mode {
        Fields::Record => (0, ""),
        Fields::Update => (1, ""),
        Fields::Add(k) => (2, k),
        Fields::Put => (3, ""),
        Fields::Set(k) => (4, k),
    };
    drive(shape, args, span, scope, s, kind, key)
}
fn drive(
    shape: &str,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    s: &Shapes,
    mode: u32,
    key: &str,
) -> Result<Ty, TypeError> {
    let f = &s.map[shape];
    let loan = index(s, shape, f);
    let (data, rows) = wire::args(args);
    let mut state = vec![0; 4 + f.len()];
    let mut result = [0; 3];
    let mut dst = Vec::new();
    let size = 256 + 2 * shape.len() + loan.data.len() + data.len();
    let (mut reply, mut tag) = (0, 0);
    let (mut actual, mut want, mut display) = (String::new(), String::new(), String::new());
    loop {
        dst.resize(size + want.len() + display.len(), 0);
        let code = k::ct_records_step(
            mode,
            reply,
            tag,
            shape.as_bytes(),
            key.as_bytes(),
            &loan.data,
            &data,
            actual.as_bytes(),
            want.as_bytes(),
            display.as_bytes(),
            &loan.w,
            &rows,
            &mut state,
            &mut result,
            &mut dst,
        )
        .unwrap();
        work(result[2]);
        let id = match code {
            0 => return Ok(Ty::Record(shape.into())),
            1 => {
                let t = infer(&args[0], scope, s)?;
                reply = 1;
                tag = wire::tag(&t);
                actual = wire::name(&t).into();
                display = t.to_string();
                continue;
            }
            2 => {
                let value = wire::child(&args[(result[0] / 2 - 1) as usize]);
                let ty = infer(value, scope, s)?;
                let expected = &f[result[1] as usize].1;
                if checks::accepts_expr(expected, value, &ty, scope, s) {
                    reply = 2;
                } else {
                    reply = 3;
                    want = expected.to_string();
                    display = ty.to_string();
                }
                continue;
            }
            3 => "type-record-base",
            4 => "type-write-add-key",
            5 => "type-write-key-change",
            6 => "type-record-unknown-field",
            7 => "type-record-duplicate",
            8 => "type-argument",
            9 => "type-legacy-record-copy",
            10 => "type-record-missing",
            _ => panic!("invalid record step {code}"),
        };
        let at = if result[0] == 0 {
            span
        } else {
            let arg = &args[(result[0] / 2 - 1) as usize];
            if result[0] % 2 == 0 {
                arg.span()
            } else {
                wire::child(arg).span()
            }
        };
        return err(id, message(dst, result[1]), at);
    }
}
pub(crate) fn nominal(e: &mut TypeError, s: &Shapes, file: &contract_syntax::File) {
    let (data, names, fields, defs) = wire::nominal(s, file);
    let mut order = vec![0; names.len() / 4];
    let mut dst = vec![0; 256 + 5 * e.message.len()];
    let len = k::ct_records_nominal(
        e.message.as_bytes(),
        e.span.source_id,
        &data,
        &names,
        &fields,
        &defs,
        &mut order,
        &mut dst,
    )
    .unwrap();
    assert!((len as usize) <= dst.len());
    e.message.push_str(&message(dst, len));
}
