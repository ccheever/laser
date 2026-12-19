//! @ref LLP 0050.001.008#bind-a-parameter-to-its-physical-field
//! The slice names a logical lane. Its physical root points at record
//! zero, including any leading fields. Neither the constant evaluator
//! nor register flow proves that an access stays in that lane.
use super::{Result, identifier};
use laser_ir::{FieldLayout, IrModule, RecordDef, ScalarTy, Ty};

#[derive(Debug)]
pub struct Placement<'a> {
    pub parameter: &'a str,
    pub index: usize,
    pub root: usize,
    pub edit: bool,
    pub record: &'a RecordDef,
    pub field: &'a FieldLayout,
}

impl<'a> Placement<'a> {
    pub(super) fn bind(m: Option<&'a IrModule>, name: &str, input: &str) -> Result<Self> {
        let (param, path) = input
            .split_once('=')
            .ok_or("expected place parameter=Record.field")?;
        let (owner, field) = path.trim().split_once('.').ok_or("expected Record.field")?;
        let param = param.trim();
        if ![param, owner, field].into_iter().all(identifier) {
            return Err("expected place parameter=Record.field".into());
        }
        let m = m.ok_or("place needs entry inspection with a checked K module")?;
        let f = m
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| format!("missing specification {name}"))?;
        if f.params.iter().any(|p| {
            f.locals
                .get(p.0 as usize)
                .is_none_or(|a| a.id != *p || !a.is_param)
        }) {
            return Err("invalid local for placement parameter".into());
        }
        let mut args = f
            .params
            .iter()
            .enumerate()
            .map(|(i, p)| (i, &f.locals[p.0 as usize]))
            .filter(|(_, p)| p.name == param);
        let (index, arg) = args
            .next()
            .ok_or_else(|| format!("unknown parameter {param}"))?;
        if args.next().is_some() {
            return Err(format!("ambiguous parameter {param}"));
        }
        let Ty::Slice { elem, writable } = arg.ty else {
            return Err(format!("expected a slice parameter at {param}"));
        };
        // The ABI admits only scalars (one GPR) and slices (two).
        // flow::State::initial checks types, modes and the output register.
        let root = index
            + f.params[..index]
                .iter()
                .filter(|p| matches!(f.locals[p.0 as usize].ty, Ty::Slice { .. }))
                .count();
        let mut rows = m.records.iter().filter(|r| r.name == owner);
        let record = rows
            .next()
            .ok_or_else(|| format!("unknown record {owner}"))?;
        if rows.next().is_some()
            || record.defining_mod.is_some()
            || record.layout_request.is_none()
            || !record.fields.iter().all(|f| {
                matches!(f.ty,Ty::Scalar(t)
                if !matches!(t,ScalarTy::Unit|ScalarTy::Usize(_)))
            })
        {
            return Err(format!(
                "{owner} needs a local explicit scalar record layout"
            ));
        }
        let field = member(record, field)?;
        if field.ty != Ty::Scalar(elem) {
            return Err(format!(
                "{}.{} must match the element type of {param}",
                owner, field.name
            ));
        }
        Ok(Self {
            parameter: &arg.name,
            index,
            root,
            edit: writable,
            record,
            field,
        })
    }
}

fn member<'a>(record: &'a RecordDef, name: &str) -> Result<&'a FieldLayout> {
    let mut fields = record.fields.iter().filter(|f| f.name == name);
    match (fields.next(), fields.next()) {
        (Some(f), None) => Ok(f),
        _ => Err(format!("unknown or ambiguous field {}.{name}", record.name)),
    }
}

pub(super) fn constant(places: &[Placement], op: &str, arg: &str) -> Result<i64> {
    let (owner, field) = if op == "offsetof" {
        let (record, field) = arg
            .split_once('.')
            .ok_or("expected offsetof(Record.field)")?;
        (record, Some(field))
    } else {
        (arg, None)
    };
    let r = places
        .iter()
        .find(|p| p.record.name == owner)
        .ok_or_else(|| format!("{op} requires a place binding for {owner}"))?
        .record;
    let n = match (op, field) {
        ("sizeof", None) => r.size,
        ("alignof", None) => r.align,
        ("offsetof", Some(key)) => member(r, key)?.offset,
        _ => return Err("invalid record constant".into()),
    };
    Ok(i64::from(n))
}

#[cfg(test)]
mod tests {
    use super::super::{Entry, inspect::Plan};
    use laser_ir::IrModule;

    const K: &str = "record Row size 24 align 8:
  flag: u8 at 0
  pc: u32 at 4
  ticket: u64 at 8
  code: u8 at 16
pub fn f(x:u32, input:Slice[u8], edit dst:Slice[u32]) -> u32:
  facets no_gc, fuel
  certify no_alloc
  return x
";
    const MACHINE: &str = "machine arm64 f abi align 32:
    clobber x0,x3
    place dst=Row.pc
    inline fn bump(edit y:w,n:const):
        add y,y,#(n+alignof(Row))
    entry:
        bump(edit y: w0,n: offsetof(Row.pc))
        comptime for i in 0..<2:
            add w0,w0,#(sizeof(Row)*i+offsetof(Row.code))
        str w0,[x3],#(sizeof(Row))
        ret";

    fn k(text: &str) -> IrModule {
        let (source, _) = laser_syntax::compact::lower_selection(text).unwrap();
        let m = laser_ir::elaborate_k("test", &source, &[], None).0;
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        m
    }

    #[test]
    fn record_arithmetic_in_helpers_and_iterations() {
        let m = k(K);
        let plan = Plan::parse_in(MACHINE, Some(&m)).unwrap();
        let p = &plan.placements()[0];
        assert_eq!((p.index, p.root, p.edit, p.field.offset), (2, 3, true, 4));
        let rows = plan
            .rows()
            .iter()
            .map(|r| r.text.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            rows,
            [
                "add w0,w0,#12",
                "add w0,w0,#16",
                "add w0,w0,#40",
                "str w0,[x3],#24",
                "ret"
            ]
        );
        let other = k(K);
        assert!(
            plan.obligations(&other, std::path::Path::new("."), false)
                .unwrap_err()
                .contains("same checked")
        );
    }

    #[test]
    fn reject_erroneous_or_stale_layout_before_reading_the_stride() {
        let (k0, _) =
            laser_syntax::compact::lower_selection(&K.replace("size 24", "size 32")).unwrap();
        let invalid = laser_ir::elaborate_k("test", &k0, &[], None).0;
        assert!(invalid.has_errors());
        assert!(Plan::parse_in(MACHINE, Some(&invalid)).is_err());
        let mut m = k(K);
        assert!(m.functions[0].export_abi);
        m.records[0].fields[1].offset = 0;
        let Err(err) = Plan::parse_in(MACHINE, Some(&m)) else {
            panic!("moved field")
        };
        assert!(err.contains("layout differs"), "{err}");
    }

    #[test]
    fn placement_needs_a_checked_field_and_exact_parameter() {
        let m = k(K);
        for (a, b, msg) in [
            ("place dst=", "place x=", "slice parameter"),
            ("place dst=", "place typo=", "unknown parameter"),
            ("place dst=", "place input=", "element type"),
            (
                "place dst=",
                "place dst=Row.pc\n    place dst=",
                "duplicate placement",
            ),
            ("place dst=Row.pc", "place dst=Row.z", "ambiguous field"),
            ("place dst=Row.pc", "place dst=Row.flag", "element type"),
            ("sizeof(Row)", "sizeof(Other)", "place binding"),
            ("offsetof(Row.pc)", "offsetof(Row)", "expected offsetof"),
            ("Row.code", "Row.unknown", "machine line 9 (i=0)"),
            (
                "sizeof(Row)*i",
                "sizeof(Row)*9223372036854775807",
                "overflow",
            ),
        ] {
            let changed = MACHINE.replace(a, b);
            let Err(err) = Plan::parse_in(&changed, Some(&m)) else {
                panic!("accepted {b}")
            };
            assert!(err.contains(msg), "{b}: {err}");
        }
        assert!(
            Entry::parse(MACHINE)
                .err()
                .unwrap()
                .contains("entry inspection")
        );
        assert!(Plan::parse(MACHINE).is_err());
        let plain = k(&K
            .replace(" size 24 align 8", "")
            .replace(" at 0", "")
            .replace(" at 4", "")
            .replace(" at 8", "")
            .replace(" at 16", ""));
        let Err(err) = Plan::parse_in(MACHINE, Some(&plain)) else {
            panic!("implicit layout")
        };
        assert!(err.contains("explicit scalar"));
    }
}
