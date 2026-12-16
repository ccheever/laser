//! @ref LLP 0046.041#revision — compare one portable step with the
//! decoded machine step, for arbitrary incoming words and arbitrary
//! contents of a complete row. Only cursor and state cross the back edge.
use crate::assembly::NativeBody;
use crate::names::c_field;
use laser_ir::*;
use laser_syntax::{
    BinOp, ParamMode,
    compact::{AsmVariant, ReverseLoop},
};
use std::{collections::BTreeMap, fmt::Write};

mod decode;
mod portable;
pub(crate) mod proof;
#[cfg(test)]
mod tests;

type Word = usize;
const ONES: Word = 0;
const STATE: Word = 1;
const MEMORY: Word = STATE + 8;
type Row = [Word; 4];

#[derive(PartialEq)]
struct Step {
    state: Vec<Word>,
    columns: Vec<Row>,
}

impl Step {
    fn initial(spec: &ReverseLoop) -> Self {
        Self {
            state: (STATE..STATE + spec.lanes()).collect(),
            columns: (0..spec.edits().len())
                .map(|c| std::array::from_fn(|i| MEMORY + 4 * c + i))
                .collect(),
        }
    }
}

// Intern expression nodes without expanding repeated subexpressions.
// No probabilistic equality. A missed identity rejects the selection.
#[derive(Default)]
struct Terms(BTreeMap<(u8, Word, Word), Word>);
impl Terms {
    fn op(&mut self, op: BinOp, x: Word, y: Word) -> Word {
        let tag = match op {
            BinOp::BitAnd => 0,
            BinOp::BitOr => 1,
            BinOp::BitXor => 2,
            _ => unreachable!(),
        };
        let id = MEMORY + 16 + self.0.len();
        *self.0.entry((tag, x.min(y), x.max(y))).or_insert(id)
    }
}

pub(crate) fn validate<'a>(
    m: &'a IrModule,
    f: &IrFunction,
    v: &AsmVariant,
    spec: &ReverseLoop,
) -> Result<&'a RecordDef, String> {
    let Ty::Record(id) = f.ret_ty else {
        return Err("reverse requires a copy record".into());
    };
    let row = RecordDef::resolved(&m.records, id)
        .filter(|r| {
            Some(r.name.as_str()) == v.result_record()
                && r.defining_mod.is_none()
                && r.ownership == OwnershipKind::Copy
                && r.fields.len() == spec.lanes()
                && r.fields.iter().all(|f| f.ty == Ty::Scalar(ScalarTy::U64))
        })
        .ok_or("reverse requires one u64 field for each state word")?;
    let n = spec.edits().len();
    // The compact parser enforces the same bounds. They keep the
    // state, memory and expression identifiers in disjoint ranges.
    if !(1..=4).contains(&n) || !matches!(spec.lanes(), 2 | 4 | 6 | 8) {
        return Err("invalid reverse column or vector count".into());
    }
    if f.is_pub
        || f.export_abi
        || !f.requires.is_empty()
        || !f.ensures.is_empty()
        || f.params.len() != n + 2 + spec.lanes()
        || f.params.iter().enumerate().any(|(i, p)| {
            let local = &f.locals[p.0 as usize];
            let edit = spec.edits().get(i) == Some(&true);
            let ty = if i < n {
                Ty::Slice {
                    elem: ScalarTy::U64,
                    writable: edit,
                }
            } else if i < n + 2 {
                Ty::Scalar(ScalarTy::U32)
            } else {
                Ty::Scalar(ScalarTy::U64)
            };
            let mode = if edit {
                ParamMode::InOut
            } else {
                ParamMode::In
            };
            local.id != *p
                || local.ty != ty
                || local.mode != mode
                || local.is_project
                || v.inputs().get(i) != Some(&local.name)
        })
    {
        return Err(format!(
            "K line {}: reverse requires a private typed function without contracts",
            v.line()
        ));
    }
    let mut terms = Terms::default();
    let expected = portable::step(f, spec, &mut terms)?;
    let actual = decode::step(spec, &mut terms)?;
    if expected.state != actual.state {
        return Err("reverse state differs from portable K".into());
    }
    if expected.columns != actual.columns {
        return Err("reverse stores differ from portable K".into());
    }
    Ok(row)
}

// @ref LLP 0046.042#revision — render and prove from the same ordered
// mapping. The proof checks every index against the canonical ABI.
struct Bridge {
    columns: Vec<usize>,
    lo: usize,
    hi: usize,
    args: Vec<usize>,
    outputs: Vec<usize>,
    stride: usize,
}

impl Bridge {
    fn new(spec: &ReverseLoop) -> Self {
        let n = spec.edits().len();
        Self {
            columns: (0..n).collect(),
            lo: n,
            hi: n + 1,
            args: (n + 2..n + 2 + spec.lanes()).collect(),
            outputs: (0..spec.lanes()).collect(),
            stride: 4,
        }
    }
}

pub(crate) fn render(
    m: &IrModule,
    f: &IrFunction,
    row: &RecordDef,
    spec: &ReverseLoop,
    prefix: &str,
) -> Result<NativeBody, String> {
    let suffix = format!("__k_reverse_{}", f.name);
    let sym = format!("{prefix}{suffix}");
    if !crate::is_valid_symbol_prefix(&sym) || m.functions.iter().any(|other| other.name == suffix)
    {
        return Err("invalid or colliding reverse leaf symbol".into());
    }
    let bridge = Bridge::new(spec);
    let pairs = spec.lanes() / 2;
    let mut prelude = String::from(crate::machine::TARGET_CHECK);
    let mut types = spec
        .edits()
        .iter()
        .map(|edit| {
            if *edit {
                "uint64_t *"
            } else {
                "const uint64_t *"
            }
        })
        .collect::<Vec<_>>();
    types.push("uint64_t");
    let args = types.join(", ");
    // The external C declaration fixes the full vector argument ABI.
    // Keep the definition local and opaque to Clang's call optimizer.
    writeln!(
        prelude,
        r#"typedef uint64_t {sym}_pair __attribute__((vector_size(16)));
typedef struct {{ {sym}_pair v[{pairs}]; }} {sym}_state;
_Static_assert(sizeof({sym}_state) == {pairs} * 16, "reverse state layout");
extern {sym}_state {sym}({args}, {sym}_state) __asm__("_{sym}");
__asm__(
#if defined(__APPLE__)
        ".pushsection __TEXT,__text,regular,pure_instructions\n"
#elif defined(__ELF__)
        ".pushsection .text\n.type _{sym}, %function\n"
#else
#error Reverse leaves require Mach-O or ELF
#endif
        ".p2align 2\n_{sym}:\n""#
    )
    .unwrap();
    for w in spec.words() {
        writeln!(prelude, r#"        ".inst 0x{w:08x}\n""#).unwrap();
    }
    writeln!(
        prelude,
        r#"#if defined(__ELF__)
        ".size _{sym}, .-_{sym}\n"
#endif
        ".popsection\n");"#
    )
    .unwrap();
    let arg = |i: usize| format!("l_{}", f.params[i].0);
    let (lo, hi) = (arg(bridge.lo), arg(bridge.hi));
    let mut body = format!("    {sym}_state result = {{0}};\n");
    for (i, &slot) in bridge.args.iter().enumerate() {
        writeln!(body, "    result.v[{}][{}] = {};", i / 2, i % 2, arg(slot)).unwrap();
    }
    let mut valid = vec![format!("{lo} <= {hi}")];
    let mut actual = vec![];
    for &i in &bridge.columns {
        let c = arg(i);
        valid.push(format!("{hi} <= {c}.len"));
        actual.push(format!("({hi} ? {c}.ptr + {hi} : {c}.ptr)"));
    }
    let stride = bridge.stride;
    valid.push(format!("(({hi} - {lo}) & {}u) == 0", stride - 1));
    let valid = valid.join(" && ");
    let actual = actual.join(", ");
    writeln!(body,"    if ({valid}) {{\n        result = {sym}({actual}, (uint64_t)(({hi} - {lo}) / {stride}u), result);\n    }}").unwrap();
    for (i, &lane) in bridge.outputs.iter().enumerate() {
        writeln!(
            body,
            "    out_ret->{} = result.v[{}][{}];",
            c_field(row, i),
            lane / 2,
            lane % 2
        )
        .unwrap();
    }
    body.push_str("    return LASER_OK;\n");
    Ok(NativeBody {
        prelude,
        body,
        reference: None,
        keep_bridge: false,
    })
}
