//! @ref LLP 0002.000#62-baselines-edits-and-measurements — independent Pilot
//! differential execution retains poststate even when the actual branch traps.

use laser_core::{FileId, Json, diag::Diagnostics};
use laser_pilot::{
    Scheduler, World,
    eval::{Evaluator, program::Program},
    fault::{RuntimeResult, Trap},
    place::Place,
    value::{OPTION, Value},
};
use laser_sema::{DefId, types::IntKind};
use laser_syntax::ast::*;
use std::{
    collections::BTreeMap,
    io::Read,
    sync::{Arc, Mutex},
};

type R<T> = Result<T, String>;

fn object(entries: Vec<(&str, Json)>) -> Json {
    let mut result = Json::object();
    for (key, value) in entries {
        result.set(key, value);
    }
    result
}
fn field<'a>(value: &'a Json, name: &str) -> R<&'a Json> {
    value.get(name).ok_or_else(|| format!("missing {name}"))
}
fn text<'a>(value: &'a Json, name: &str) -> R<&'a str> {
    field(value, name)?
        .as_str()
        .ok_or_else(|| format!("{name} must be a string"))
}
fn require(condition: bool, message: &str) -> R<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}
fn path(path: &Path) -> String {
    path.segments
        .iter()
        .map(|part| part.name.name.as_str())
        .collect::<Vec<_>>()
        .join(".")
}
fn expression(stmt: &Stmt) -> R<&Expr> {
    match &stmt.kind {
        StmtKind::Expr(expr) => Ok(expr),
        _ => Err("expected source expression statement".into()),
    }
}
fn only_expression(block: &Block) -> R<&Expr> {
    require(
        block.stmts.len() == 1,
        "unexpected source envelope statements",
    )?;
    expression(&block.stmts[0])
}
fn block(expr: &Expr) -> R<&Block> {
    match &expr.kind {
        ExprKind::Block(body) => Ok(body),
        _ => Err("expected source branch block".into()),
    }
}
fn pattern_name(pattern: &Pattern) -> R<String> {
    match &pattern.kind {
        PatternKind::Binding { name, sub: None } => Ok(name.name.clone()),
        _ => Err("unsupported source binding pattern".into()),
    }
}
fn let_name(stmt: &Stmt) -> R<String> {
    match &stmt.kind {
        StmtKind::Let { pat, .. } => pattern_name(pat),
        _ => Err("expected source let".into()),
    }
}

#[derive(Clone)]
struct Branches {
    encode: Block,
    decode: Block,
    encode_input: String,
    encode_output: String,
    encode_element: String,
    integer: String,
    decode_input: String,
    decode_output: String,
    offset: String,
    tag: String,
    value_def: DefId,
    variants: BTreeMap<String, usize>,
}

fn source_program(source: &str) -> R<(Arc<Program>, Branches)> {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diagnostics);
    require(
        diagnostics.items.is_empty(),
        &format!("parse diagnostics: {:?}", diagnostics.items),
    )?;
    let tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    require(
        !diagnostics.has_errors(),
        &format!("sema diagnostics: {:?}", diagnostics.items),
    )?;
    require(
        file.items.len() == 3,
        "oracle supports only the codec source envelope",
    )?;
    let ItemKind::Enum(value_enum) = &file.items[0].kind else {
        return Err("missing source Value enum".into());
    };
    require(value_enum.name.name == "Value", "unexpected source enum")?;
    let variants = value_enum
        .variants
        .iter()
        .enumerate()
        .map(|(i, variant)| (variant.name.name.clone(), i))
        .collect::<BTreeMap<_, _>>();
    require(
        variants.len() == 4
            && ["Null", "Bool", "Int", "String"]
                .iter()
                .all(|name| variants.contains_key(*name)),
        "unexpected Value variants",
    )?;
    let ItemKind::Fn(encoder) = &file.items[1].kind else {
        return Err("missing encoder".into());
    };
    let ItemKind::Fn(decoder) = &file.items[2].kind else {
        return Err("missing decoder".into());
    };
    require(
        encoder.name.name == "encode"
            && encoder.params.len() == 2
            && decoder.name.name == "decode"
            && decoder.params.len() == 1,
        "unexpected codec functions",
    )?;
    let FnBody::Block(encoder_body) = &encoder.body else {
        return Err("missing encoder body".into());
    };
    let ExprKind::For {
        pat: element,
        body: outer,
        ..
    } = &only_expression(encoder_body)?.kind
    else {
        return Err("missing encoder iteration".into());
    };
    let ExprKind::Match {
        arms: encode_arms, ..
    } = &only_expression(outer)?.kind
    else {
        return Err("missing encoder dispatch".into());
    };
    let encode_arms = encode_arms.iter().filter(|arm| matches!(&arm.pat.kind, PatternKind::TupleStruct { path: p, .. } if path(p) == "Value.Int")).collect::<Vec<_>>();
    require(
        encode_arms.len() == 1 && encode_arms[0].guard.is_none(),
        "ambiguous integer encoder selector",
    )?;
    let PatternKind::TupleStruct { fields, .. } = &encode_arms[0].pat.kind else {
        unreachable!()
    };
    require(fields.len() == 1, "unexpected integer encoder payload")?;
    let FnBody::Block(decoder_body) = &decoder.body else {
        return Err("missing decoder body".into());
    };
    require(decoder_body.stmts.len() == 4, "unexpected decoder envelope")?;
    let ExprKind::While { body: dispatch, .. } = &expression(&decoder_body.stmts[2])?.kind else {
        return Err("missing decoder iteration".into());
    };
    require(dispatch.stmts.len() == 3, "unexpected decoder dispatch")?;
    let ExprKind::Match {
        arms: decode_arms, ..
    } = &expression(&dispatch.stmts[2])?.kind
    else {
        return Err("missing decoder match".into());
    };
    let decode_arms = decode_arms
        .iter()
        .filter(|arm| matches!(arm.pat.kind, PatternKind::Lit(Lit::Int(2))))
        .collect::<Vec<_>>();
    require(
        decode_arms.len() == 1 && decode_arms[0].guard.is_none(),
        "ambiguous tag-2 decoder selector",
    )?;
    let program = Arc::new(Program::new(std::slice::from_ref(&file), &tables));
    let branches = Branches {
        encode: block(&encode_arms[0].body)?.clone(),
        decode: block(&decode_arms[0].body)?.clone(),
        encode_input: encoder.params[0].name.name.clone(),
        encode_output: encoder.params[1].name.name.clone(),
        encode_element: pattern_name(element)?,
        integer: pattern_name(&fields[0])?,
        decode_input: decoder.params[0].name.name.clone(),
        decode_output: let_name(&decoder_body.stmts[0])?,
        offset: let_name(&decoder_body.stmts[1])?,
        tag: let_name(&dispatch.stmts[0])?,
        value_def: *program
            .names
            .get("Value")
            .ok_or("missing checked Value definition")?,
        variants,
    };
    Ok((program, branches))
}

fn integer(value: &Json, kind: IntKind) -> R<Value> {
    let raw = value
        .as_str()
        .ok_or("integers must be decimal strings")?
        .parse::<i128>()
        .map_err(|_| "invalid integer")?;
    let (lo, hi) = kind.range();
    require(
        (lo..=hi).contains(&raw),
        "input integer outside actual Pilot kind range",
    )?;
    Ok(Value::Int { kind, value: raw })
}
fn bytes(value: &Json) -> R<Value> {
    let values = value
        .as_array()
        .ok_or("byte buffer must be an array")?
        .iter()
        .map(|value| {
            let byte = value.as_i64().ok_or("byte must be an exact JSON integer")?;
            require((0..=255).contains(&byte), "byte outside u8 range")?;
            Ok(Value::Int {
                kind: IntKind::U8,
                value: byte as i128,
            })
        })
        .collect::<R<Vec<_>>>()?;
    Ok(Value::List(values))
}
fn codec_value(value: &Json, branches: &Branches) -> R<Value> {
    let name = text(value, "kind")?;
    let payload = match name {
        "Null" => vec![],
        "Bool" => vec![Value::Bool(
            field(value, "value")?
                .as_bool()
                .ok_or("Bool payload must be bool")?,
        )],
        "Int" => vec![integer(field(value, "value")?, IntKind::I64)?],
        "String" => vec![Value::string(text(value, "value")?.to_string())],
        _ => return Err("unsupported prior Value variant".into()),
    };
    Ok(Value::Enum {
        def: branches.value_def,
        variant: branches.variants[name],
        payload,
    })
}
fn codec_values(value: &Json, branches: &Branches) -> R<Value> {
    Ok(Value::List(
        value
            .as_array()
            .ok_or("output prefix must be an array")?
            .iter()
            .map(|value| codec_value(value, branches))
            .collect::<R<Vec<_>>>()?,
    ))
}
fn snapshot(value: &Value, branches: &Branches) -> RuntimeResult<Json> {
    Ok(match value {
        Value::Unit => Json::Null,
        Value::Bool(value) => (*value).into(),
        Value::Int {
            kind: IntKind::U8,
            value,
        } => (*value as u32).into(),
        Value::Int { value, .. } => value.to_string().into(),
        Value::Str(value) => value.to_string().into(),
        Value::List(values) => Json::Array(
            values
                .iter()
                .map(|value| snapshot(value, branches))
                .collect::<RuntimeResult<Vec<_>>>()?,
        ),
        Value::Enum {
            def,
            variant,
            payload,
        } if *def == branches.value_def => {
            let name = branches
                .variants
                .iter()
                .find_map(|(name, index)| (*index == *variant).then_some(name))
                .ok_or_else(|| Trap::new("E_ORACLE", "unexpected source Value variant"))?;
            let mut result = object(vec![("kind", name.as_str().into())]);
            if let Some(value) = payload.first() {
                result.set("value", snapshot(value, branches)?);
            }
            result
        }
        _ => return Err(Trap::new("E_ORACLE", "unsupported poststate value")),
    })
}

fn execute(program: Arc<Program>, branches: &Branches, case: &Json) -> R<Json> {
    let kind = text(case, "kind")?;
    let mut environment = BTreeMap::new();
    let (body, output_name, input_name) = match kind {
        "encode" => {
            let n = integer(field(case, "n")?, IntKind::I64)?;
            let element = Value::Enum {
                def: branches.value_def,
                variant: branches.variants["Int"],
                payload: vec![n.clone()],
            };
            environment.insert(branches.integer.clone(), n);
            environment.insert(branches.encode_element.clone(), element.clone());
            environment.insert(branches.encode_input.clone(), Value::List(vec![element]));
            environment.insert(
                branches.encode_output.clone(),
                bytes(field(case, "output")?)?,
            );
            (
                branches.encode.clone(),
                branches.encode_output.clone(),
                None,
            )
        }
        "decode" => {
            environment.insert(branches.decode_input.clone(), bytes(field(case, "input")?)?);
            environment.insert(
                branches.offset.clone(),
                integer(field(case, "offset")?, IntKind::Size)?,
            );
            environment.insert(
                branches.tag.clone(),
                Value::Int {
                    kind: IntKind::U8,
                    value: 2,
                },
            );
            environment.insert(
                branches.decode_output.clone(),
                codec_values(field(case, "output")?, branches)?,
            );
            (
                branches.decode.clone(),
                branches.decode_output.clone(),
                Some(branches.decode_input.clone()),
            )
        }
        _ => return Err("case kind must be encode or decode".into()),
    };
    let mut scheduler = Scheduler::new(World::new("complete-oracle", true));
    program.configure_world(scheduler.world_mut());
    let environment = environment
        .into_iter()
        .map(|(name, value)| (name, scheduler.world_mut().heap.cell(value)))
        .collect::<BTreeMap<String, Place>>();
    let output_place = environment[&output_name].clone();
    let offset_place = (kind == "decode").then(|| environment[&branches.offset].clone());
    let input_place = input_name.map(|name| environment[&name].clone());
    let report = Arc::new(Mutex::new(None));
    let report_slot = report.clone();
    let branch_info = branches.clone();
    let task = scheduler
        .spawn_root(Box::new(move |cx| {
            let result = Evaluator::with_env(program, cx, vec![environment]).run_block(&body);
            let (status, trap, span) = match &result {
                Ok(Value::Unit) => ("Continue", Json::Null, Json::Null),
                Ok(Value::Enum {
                    def: OPTION,
                    variant: 0,
                    payload,
                }) if payload.is_empty() => ("None", Json::Null, Json::Null),
                Ok(_) => {
                    return Err(Trap::new(
                        "E_ORACLE",
                        "selected block returned unsupported value",
                    ));
                }
                Err(error) => (
                    "Trap",
                    error.code.into(),
                    Json::Array(vec![error.span.start.into(), error.span.end.into()]),
                ),
            };
            // Read the arena directly before scheduler cleanup. A Pilot trap marks
            // World invalid, but the exact pre-trap cells remain available here.
            let heap = &cx.world().heap;
            let output = snapshot(&heap.read(&output_place)?, &branch_info)?;
            let offset = offset_place
                .map(|place| {
                    heap.read(&place)
                        .and_then(|value| snapshot(&value, &branch_info))
                })
                .transpose()?
                .unwrap_or(Json::Null);
            let input = input_place
                .map(|place| {
                    heap.read(&place)
                        .and_then(|value| snapshot(&value, &branch_info))
                })
                .transpose()?
                .unwrap_or(Json::Null);
            *report_slot
                .lock()
                .map_err(|_| Trap::new("E_ORACLE", "report mutex poisoned"))? = Some(object(vec![
                ("status", status.into()),
                ("trap", trap),
                ("offset", offset),
                ("output", output),
                ("input", input),
                ("span", span),
            ]));
            result
        }))
        .map_err(|error| error.message)?;
    scheduler
        .run_until_idle()
        .map_err(|error| format!("scheduler: {}: {}", error.code, error.message))?;
    if let Some(Err(error)) = scheduler.result(task) {
        if error.code == "E_ORACLE" {
            return Err(error.message.clone());
        }
    }
    report
        .lock()
        .map_err(|_| "report mutex poisoned")?
        .clone()
        .ok_or_else(|| "Pilot produced no poststate report".into())
}

fn run(path: &str, source: &str, input: &Json) -> R<Json> {
    let (program, branches) = source_program(source)?;
    let cases = field(input, "cases")?
        .as_array()
        .ok_or("cases must be an array")?;
    let reports = cases
        .iter()
        .map(|case| execute(program.clone(), &branches, case))
        .collect::<R<Vec<_>>>()?;
    Ok(object(vec![
        ("schema", "laser-codec-pilot-branch-oracle-v1".into()),
        (
            "source",
            object(vec![("path", path.into()), ("bytes", source.len().into())]),
        ),
        ("cases", Json::Array(reports)),
    ]))
}

fn primitive_probes() -> R<Json> {
    let host_length = Value::size(usize::MAX)
        .as_int()
        .map_err(|error| error.message)?;
    let (_, size_maximum) = IntKind::Size.range();
    let cases = [
        (
            "host_usize_max_len_minus_cursor_1",
            BinOp::Sub,
            host_length,
            1,
        ),
        ("size_max_cursor_add_1", BinOp::Add, size_maximum, 1),
        ("size_max_len_minus_cursor_1", BinOp::Sub, size_maximum, 1),
    ]
    .into_iter()
    .map(|(name, op, left, right)| {
        let result = laser_pilot::numbers::integer(op, IntKind::Size, left, right);
        let (status, trap, value) = match result {
            Ok(Value::Int { value, .. }) => ("Continue", Json::Null, value.to_string().into()),
            Ok(_) => return Err("numeric probe returned a non-integer".into()),
            Err(error) => ("Trap", error.code.into(), Json::Null),
        };
        Ok(object(vec![
            ("name", name.into()),
            ("type", "size".into()),
            ("op", op.symbol().into()),
            ("left", left.to_string().into()),
            ("right", right.to_string().into()),
            ("status", status.into()),
            ("trap", trap),
            ("value", value),
        ]))
    })
    .collect::<R<Vec<_>>>()?;
    Ok(object(vec![
        ("schema", "laser-codec-pilot-primitive-probes-v1".into()),
        ("usize_bits", usize::BITS.into()),
        ("buffer_allocated", false.into()),
        ("host_length_constructor", "Value::size(usize::MAX)".into()),
        ("cases", Json::Array(cases)),
    ]))
}
fn main() {
    let result = (|| {
        let args = std::env::args().skip(1).collect::<Vec<_>>();
        if args.as_slice() == ["--primitive-probes"] {
            return primitive_probes();
        }
        require(
            args.len() == 1,
            "usage: complete-pilot-oracle SOURCE.lsr < cases.json",
        )?;
        let source = std::fs::read_to_string(&args[0]).map_err(|error| error.to_string())?;
        let mut input = String::new();
        std::io::stdin()
            .read_to_string(&mut input)
            .map_err(|error| error.to_string())?;
        run(
            &args[0],
            &source,
            &Json::parse(&input).map_err(|error| error.to_string())?,
        )
    })();
    match result {
        Ok(result) => println!("{}", result.to_string_compact()),
        Err(error) => {
            eprintln!("Pilot oracle failed: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests;
