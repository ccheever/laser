//! @ref LLP 0049.017.010.001#typed-edit-equations
//! Export checked portable commands for an independent proof. The query
//! has no graph, certificate, optimization, or build selection authority.
use laser_ir::{IrFunction, IrModule, LocalId, RecordDef, ScalarTy, Ty};
use laser_syntax::ParamMode;
use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::Path;

mod body;

type Result<T> = std::result::Result<T, String>;
type Target<'a> = (&'a IrModule, &'a IrFunction);
const U32: Ty = Ty::Scalar(ScalarTy::U32);
const BOOL: Ty = Ty::Scalar(ScalarTy::Bool);
const BYTES: Ty = Ty::Slice {
    elem: ScalarTy::U8,
    writable: false,
};
const WORDS: Ty = Ty::Slice {
    elem: ScalarTy::U32,
    writable: true,
};

fn bits(t: Ty) -> Result<usize> {
    match t {
        Ty::Scalar(ScalarTy::U8) => Ok(8),
        U32 => Ok(32),
        Ty::Scalar(ScalarTy::U64) => Ok(64),
        _ => Err("expected an unsigned scalar".into()),
    }
}

fn shape(m: &IrModule, t: Ty) -> Result<String> {
    let Ty::Record(id) = t else {
        let n = bits(t)?;
        return Ok(format!(
            "⟨.scalar, [], [], {a}, {a}, [⟨[], {n}, 0, {a}, {a}⟩]⟩",
            a = n / 8
        ));
    };
    let r = RecordDef::resolved(&m.records, id).ok_or("unresolved return record")?;
    if r.fields.is_empty() || r.fields.len() > 256 || r.ownership != laser_ir::OwnershipKind::Copy {
        return Err("expected 1..256 plain scalar fields".into());
    }
    let layout = match r.layout_kind {
        laser_ir::LayoutKind::Default => ".standard",
        laser_ir::LayoutKind::SlabIbslV1 => ".slab",
        laser_ir::LayoutKind::ReprC => ".reprC",
    };
    let fields = r
        .fields
        .iter()
        .map(|f| {
            Ok(format!(
                "⟨{:?}, {}, {}, {}, {}⟩",
                f.name.as_bytes(),
                bits(f.ty)?,
                f.offset,
                f.size,
                f.align
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(format!(
        "⟨{layout}, {:?}, {:?}, {}, {}, [{}]⟩",
        r.origin(&m.name).as_bytes(),
        r.name.as_bytes(),
        r.size,
        r.align,
        fields.join(", ")
    ))
}

fn mode(f: &IrFunction) -> Result<Vec<&'static str>> {
    if !f.validated.is_empty()
        || !f.requires.is_empty()
        || !f.ensures.is_empty()
        || f.facets.fail_sum.is_some()
        || f.facets.raw
        || f.locals.len() > 65536
    {
        return Err("expected a plain function without contracts or failure effects".into());
    }
    let params = f
        .params
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let p = &f.locals[id.0 as usize];
            match (p.ty, p.mode) {
                (BYTES, ParamMode::In) if id.0 as usize == i && !p.is_project => Ok(".bytes"),
                (WORDS, ParamMode::InOut) if id.0 as usize == i && !p.is_project => Ok(".words"),
                _ => Err("expected byte inputs and one edited u32 view".to_string()),
            }
        })
        .collect::<Result<Vec<_>>>()?;
    if params.iter().filter(|&&s| s == ".words").count() != 1 {
        return Err("expected exactly one edited u32 view".into());
    }
    Ok(params)
}

fn export(file: &str, keys: &[String]) -> Result<String> {
    let path = Path::new(file);
    if !path.is_file()
        || path.extension().is_none_or(|x| x != "lsrk")
        || keys.is_empty()
        || keys.len() > 64
    {
        return Err("expected a K application and 1..64 qualified definitions".into());
    }
    let (program, _) = crate::project::load(path, None, false)?;
    if program.has_errors() || program.k_sources.is_empty() {
        return Err("expected a checked K project".into());
    }
    let root = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid root")?;
    let mut earlier = vec![];
    let mut seen = BTreeSet::new();
    let mut out = String::from(
        "import LaserCheck.EditProduct\nnamespace Quoted\nopen Laser.Edit Laser.Edit.K.Product\n",
    );
    for (i, key) in keys.iter().enumerate() {
        let (module, name) = key.split_once('.').ok_or("expected module.function")?;
        if !seen.insert(key)
            || !program.k_sources.contains_key(module)
            || (i + 1 == keys.len() && module != root)
        {
            return Err("list distinct K definitions ending in the requested application".into());
        }
        let mut ms = program.modules.iter().filter(|m| m.name == module);
        let m = ms.next().ok_or("unknown module")?;
        m.validate_record_slots()?;
        let mut fs = m.functions.iter().filter(|f| f.name == name && f.is_pub);
        let f = fs
            .next()
            .ok_or_else(|| format!("missing public function {key}"))?;
        if ms.next().is_some() || fs.next().is_some() {
            return Err("ambiguous definition".into());
        }
        let modes = mode(f)?;
        writeln!(out, "def name{i} : List Nat := {:?}", key.as_bytes()).unwrap();
        writeln!(out, "def modes{i} : List Mode := [{}]", modes.join(", ")).unwrap();
        writeln!(out, "def shape{i} : Shape := {}", shape(m, f.ret_ty)?).unwrap();
        body::emit(&mut out, i, (m, f), &earlier).map_err(|e| format!("{key}: {e}"))?;
        if out.len() > 1_000_000 {
            return Err("edit question exceeds one megabyte".into());
        }
        earlier.push((m, f));
    }
    out.push_str("end Quoted\n");
    Ok(out)
}

pub(super) fn query(args: &[String], json: bool) -> i32 {
    let [file, keys @ .., flag] = args else {
        eprintln!("expected a K application, definitions and --proof-input");
        return 2;
    };
    if json || flag != "--proof-input" || keys.iter().any(|k| k.starts_with('-')) {
        eprintln!("usage: laser query edit <file.lsrk> module.function ... --proof-input");
        return 2;
    }
    match export(file, keys) {
        Ok(s) => {
            print!("{s}");
            0
        }
        Err(e) => {
            eprintln!("edit: {e}");
            1
        }
    }
}
