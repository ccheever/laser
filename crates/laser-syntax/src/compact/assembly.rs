//! Register-only target alternatives. Never forward user strings to a C
//! compiler or assembler. Validate the portable signature and every variant
//! even when the selected backend will only use the ordinary K body.
use super::{
    Line, Result,
    expressions::{name, signature},
    rows,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operand {
    Out,
    Tmp,
    Input(usize),
    Immediate(u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instruction {
    pub opcode: String,
    pub operands: Vec<Operand>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsmVariant {
    binding: Option<(String, String)>,
    line: usize,
    function: String,
    arch: String,
    width: u8,
    inputs: Vec<String>,
    instructions: Vec<Instruction>,
    fixed: Option<super::MachineLeaf>,
    reverse: Option<super::ReverseLoop>,
    result_record: Option<String>,
}

impl AsmVariant {
    pub fn binding(&self) -> Option<(&str, &str)> {
        self.binding
            .as_ref()
            .map(|(base, map)| (base.as_str(), map.as_str()))
    }
    pub fn reverse(&self) -> Option<&super::ReverseLoop> {
        self.reverse.as_ref()
    }
    pub fn fixed(&self) -> Option<&super::MachineLeaf> {
        self.fixed.as_ref()
    }
    pub fn result_record(&self) -> Option<&str> {
        self.result_record.as_deref()
    }
    pub fn line(&self) -> usize {
        self.line
    }
    pub fn arch(&self) -> &str {
        &self.arch
    }
    pub fn function(&self) -> &str {
        &self.function
    }
    pub fn width(&self) -> u8 {
        self.width
    }
    pub fn inputs(&self) -> &[String] {
        &self.inputs
    }

    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }

    fn parse(
        header: &[&str],
        arch: &str,
        body: &[&str],
        line: usize,
        suite: &rows::Suite<'_>,
    ) -> Result<Self> {
        signature(header)?;
        let header = header.strip_prefix(&["pub"]).unwrap_or(header);
        let ["fn", id, "(", params @ .., ")", "->", ty, ":"] = header else {
            return Err("expected a scalar function".into());
        };
        if let ["reverse", ops @ ..] = body {
            if arch != "arm64" || !name(ty) {
                return Err("reverse requires an Arm64 target and a copy record result".into());
            }
            let args = super::expressions::parameters(params)?;
            return Ok(Self {
                binding: None,
                line,
                function: id.to_string(),
                arch: arch.to_string(),
                width: 64,
                inputs: args.iter().map(|p| p.name.to_string()).collect(),
                instructions: vec![],
                fixed: None,
                result_record: Some(ty.to_string()),
                reverse: Some(super::ReverseLoop::parse(&args, ops)?),
            });
        }
        let block = body.first() == Some(&"block");
        let record = block
            && name(ty)
            && !matches!(
                *ty,
                "u8" | "u16"
                    | "u32"
                    | "u64"
                    | "i8"
                    | "i16"
                    | "i32"
                    | "i64"
                    | "f32"
                    | "f64"
                    | "bool"
                    | "unit"
                    | "usize"
                    | "isize"
            );
        let width = match *ty {
            "u32" => 32,
            "u64" => 64,
            _ if record => 64,
            _ => {
                return Err(
                    "assembly results require u32 or u64, or a named block result record".into(),
                );
            }
        };
        let fixed = body.strip_prefix(&[if block { "block" } else { "fixed" }]);
        let mut units = vec![];
        let operand_type = if record { "u64" } else { *ty };
        let mut inputs = vec![];
        for part in params.split(|t| *t == ",") {
            let mut unit = 0;
            let arg = match part {
                [key, ":", "Slice", "[", t @ ("u8" | "u32" | "u64"), "]"] if fixed.is_some() => {
                    unit = match *t {
                        "u64" => 8,
                        "u32" => 4,
                        _ => 1,
                    };
                    key
                }
                [key] => key,
                [key, ":", t] if *t == operand_type => key,
                _ if record => {
                    return Err("use u64 inputs or immutable byte or word views".into());
                }
                _ => return Err("use by-value inputs of the result type".into()),
            };
            if !name(arg) || matches!(*arg, "out" | "tmp") || inputs.iter().any(|s| s == arg) {
                return Err(format!("invalid, reserved or repeated operand {arg}"));
            }
            units.push(unit);
            inputs.push(arg.to_string());
        }
        // A shared type on the right also governs preceding bare names.
        let mut unit = 0;
        for (part, width) in params.rsplit(|t| *t == ",").zip(units.iter_mut().rev()) {
            if part.len() == 1 {
                *width = unit;
            } else {
                unit = *width;
            }
        }
        if !(1..=6).contains(&inputs.len()) || fixed.is_none() && !(1..=12).contains(&body.len()) {
            return Err("expected 1–6 inputs and 1–12 quoted instructions".into());
        }
        if !matches!(arch, "arm64" | "x86_64") {
            return Err("expected arm64 or x86_64".into());
        }
        let mut variant = Self {
            binding: None,
            line,
            function: id.to_string(),
            arch: arch.to_string(),
            width,
            inputs,
            instructions: vec![],
            fixed: None,
            reverse: None,
            result_record: record.then(|| ty.to_string()),
        };
        if let Some(ops) = fixed {
            if arch != "arm64" || width != 64 {
                return Err("fixed leaves require arm64 and a u64 result".into());
            }
            suite.check(&variant.inputs)?;
            let leaf = super::MachineLeaf::parse_at(ops, &units, block, &suite.origins)?;
            if record != (leaf.output_registers().len() > 1) {
                return Err("named outputs require a record result and vice versa".into());
            }
            variant.fixed = Some(leaf);
            return Ok(variant);
        }
        let mut defined = [false; 2];
        for token in body {
            let text = token
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or("quote each instruction separately")?;
            let (op, tail) = text
                .trim()
                .split_once(char::is_whitespace)
                .ok_or("expected mnemonic and operands")?;
            let operands = tail
                .split(',')
                .map(|s| variant.operand(s.trim()))
                .collect::<Result<Vec<_>>>()?;
            let (dst, read_dst, immediate) = variant.shape(op, operands.len())?;
            let register = match operands[dst] {
                Operand::Out => 0,
                Operand::Tmp => 1,
                _ => return Err("write only {out} or {tmp}".into()),
            };
            for (i, arg) in operands.iter().enumerate() {
                if (immediate == Some(i)) != matches!(arg, Operand::Immediate(_)) {
                    return Err(format!("wrong register or immediate form for {op}"));
                }
                if i == dst && !read_dst {
                    continue;
                }
                if (*arg == Operand::Out && !defined[0]) || (*arg == Operand::Tmp && !defined[1]) {
                    return Err(format!("{op} reads a result before writing it"));
                }
            }
            defined[register] = true;
            variant.instructions.push(Instruction {
                opcode: op.into(),
                operands,
            });
        }
        if !defined[0] {
            return Err("assembly must initialize {out}".into());
        }
        Ok(variant)
    }

    fn operand(&self, s: &str) -> Result<Operand> {
        if let Some(id) = s.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            return match id {
                "out" => Ok(Operand::Out),
                "tmp" => Ok(Operand::Tmp),
                _ => self
                    .inputs
                    .iter()
                    .position(|k| k == id)
                    .map(Operand::Input)
                    .ok_or_else(|| format!("unknown operand {{{id}}}")),
            };
        }
        if let Ok(n) = s.parse::<u8>()
            && n < self.width
            && s.bytes().all(|c| c.is_ascii_digit())
        {
            return Ok(Operand::Immediate(n));
        }
        Err(format!(
            "expected a named register or shift below {}, got {s}",
            self.width
        ))
    }

    // Destination, whether it is also read, and the sole immediate position.
    // x86 uses AT&T operand order. Only baseline instructions with a total,
    // full-width result and no implicit data registers are eligible.
    fn shape(&self, op: &str, n: usize) -> Result<(usize, bool, Option<usize>)> {
        let unary = (0, false, None);
        match (self.arch.as_str(), op, n) {
            ("arm64", "mov" | "rev" | "rev16" | "rbit" | "clz" | "cls" | "neg" | "mvn", 2) => {
                Ok(unary)
            }
            ("arm64", "rev32", 2) if self.width == 64 => Ok(unary),
            (
                "arm64",
                "add" | "sub" | "eor" | "orr" | "and" | "bic" | "orn" | "eon" | "mul" | "lslv"
                | "lsrv" | "asrv" | "rorv",
                3,
            ) => Ok(unary),
            ("arm64", "umulh" | "smulh", 3) if self.width == 64 => Ok(unary),
            ("arm64", "madd" | "msub", 4) => Ok(unary),
            ("arm64", "ror" | "lsl" | "lsr" | "asr", 3) => Ok((0, false, Some(2))),
            ("x86_64", "mov", 2) => Ok((1, false, None)),
            ("x86_64", "bswap" | "neg" | "not", 1) => Ok((0, true, None)),
            ("x86_64", "xor" | "and" | "or" | "add" | "sub" | "imul", 2) => Ok((1, true, None)),
            ("x86_64", "rol" | "ror" | "shl" | "shr" | "sar", 2) => Ok((1, true, Some(0))),
            _ => Err(format!(
                "unsupported {op} form for {} u{}",
                self.arch, self.width
            )),
        }
    }
}

pub(super) fn extract<'a>(lines: Vec<Line<'a>>) -> Result<(Vec<Line<'a>>, Vec<AsmVariant>)> {
    let mut ordinary: Vec<Line<'a>> = Vec::new();
    let mut variants: Vec<AsmVariant> = vec![];
    let mut header: Option<Vec<&str>> = None;
    let mut template: Option<(usize, rows::Suite<'a>)> = None;
    let mut instances = Vec::new();
    let mut start = 0;
    let mut lines = lines.into_iter().peekable();
    while let Some(row) = lines.next() {
        if row.machine.is_some() {
            return Err(format!(
                "K line {}: orphaned assembly instruction",
                row.number
            ));
        }
        let t = row.tokens.as_slice();
        if t == ["unsafe", "asm"] {
            return Err(format!(
                "K line {}: expected a target and a quoted instruction",
                row.number
            ));
        }
        if let ["unsafe", "asm", arch, body @ ..] = t {
            let err = |reason: &str| format!("K line {}: {reason}", row.number);
            let h = header.as_ref().filter(|_| row.depth == 1).ok_or_else(|| {
                err("place unsafe asm directly below a top-level function signature")
            })?;
            // @ref LLP 0049.016.003#revision — all sibling instances
            // refer to the original block. A bind never becomes a template.
            let v = if let ("arm64", ["bind", id, "(", pairs @ .., ")"]) = (*arch, body) {
                if h.first() != Some(&"fn")
                    || !name(id)
                    || id.starts_with("__")
                    || ordinary[..start]
                        .iter()
                        .rev()
                        .find(|r| !r.tokens.is_empty())
                        .is_some_and(|r| r.tokens.first() == Some(&"@"))
                {
                    return Err(err(
                        "bind needs an unattributed private function and a local name",
                    ));
                }
                let (index, source) = template
                    .as_ref()
                    .ok_or_else(|| err("bind must follow its inline block"))?;
                let base = &variants[*index];
                if instances.len() >= 32 {
                    return Err(err("at most 32 register instances per module"));
                }
                let ops: Vec<_> = source.tokens.iter().map(String::as_str).collect();
                let (leaf, map) = base
                    .fixed()
                    .ok_or_else(|| err("bind needs an inline block"))?
                    .bind_at(&ops[1..], pairs, &source.origins)
                    .map_err(|e| match e.strip_prefix("K line ") {
                        Some(original) => err(&format!("remapping original line {original}")),
                        None => err(&e),
                    })?;
                instances.push((start, *id, row.number));
                AsmVariant {
                    binding: Some((base.function.clone(), map)),
                    function: id.to_string(),
                    fixed: Some(leaf),
                    line: row.number,
                    ..base.clone()
                }
            } else {
                if body.first() == Some(&"bind") {
                    return Err(err("expected unsafe asm arm64 bind name(v0=v3)"));
                }
                // @ref LLP 0049.018.000#revision — own the original operands
                // until all sibling binds have been independently checked.
                let mut suite = rows::Suite::default();
                let operands;
                let body = if rows::opener(t) {
                    suite = rows::Suite::collect(body, row.number, &mut lines)?;
                    operands = suite.tokens.iter().map(String::as_str).collect::<Vec<_>>();
                    operands.as_slice()
                } else {
                    body
                };
                let v = AsmVariant::parse(h, arch, body, row.number, &suite)
                    .map_err(|e| if e.starts_with("K line ") { e } else { err(&e) })?;
                template = if *arch == "arm64" && body.first() == Some(&"block") {
                    if suite.tokens.is_empty() {
                        suite.tokens = body.iter().map(|s| s.to_string()).collect();
                    }
                    Some((variants.len(), suite))
                } else {
                    None
                };
                v
            };
            if variants
                .iter()
                .any(|other| other.function == v.function && other.arch == v.arch)
            {
                return Err(err("duplicate assembly target for this function"));
            }
            variants.push(v);
            continue;
        }
        if !t.is_empty() {
            template = None;
            start = ordinary.len();
            header = if row.depth == 0 && matches!(t, ["fn", ..] | ["pub", "fn", ..]) {
                Some(t.to_vec())
            } else {
                None
            };
        }
        ordinary.push(row);
    }
    if !variants.is_empty() && ordinary.iter().any(|l| l.tokens.first() == Some(&"owner")) {
        return Err("assembly currently requires a standalone K module without owners".into());
    }
    // Clone only original private definitions. Keep body source spans,
    // including all contracts. Never copy surrounding attributes.
    let original = ordinary.len();
    if !instances.is_empty()
        && ordinary
            .iter()
            .rev()
            .find(|r| !r.tokens.is_empty())
            .is_some_and(|r| r.tokens.first() == Some(&"@"))
    {
        return Err("expected a declaration after the final attribute".into());
    }
    let mut generated = Vec::new();
    for (i, id, line) in instances {
        let end = (i + 1..original)
            .find(|&j| ordinary[j].depth == 0 && !ordinary[j].tokens.is_empty())
            .unwrap_or(original);
        if generated.len() + end - i > 4096 {
            return Err(format!("K line {line}: bind expands more than 4096 rows"));
        }
        if ordinary
            .iter()
            .any(|r| matches!(r.tokens.as_slice(), ["fn", n, ..] | ["pub","fn",n,..] if *n==id))
        {
            return Err(format!("K line {line}: duplicate bind function {id}"));
        }
        for (j, r) in ordinary[i..end].iter().enumerate() {
            let mut tokens = r.tokens.clone();
            if j == 0 {
                tokens[1] = id;
            }
            generated.push(Line {
                tokens,
                number: if j == 0 { line } else { r.number },
                depth: r.depth,
                notices: vec![],
                declaration: None,
                machine: None,
                comment: None,
            });
        }
    }
    ordinary.extend(generated);
    Ok((ordinary, variants))
}

#[test]
fn bind_preserves_private_body_and_rejects_invalid_instances() {
    let src = r#"fn twice(x:u64)->u64:
  unsafe asm arm64 block inline "add x0, x0, x0"
  unsafe asm arm64 bind again(x0=x3)
  unsafe asm arm64 bind third(x0=x4)
  facets no_gc, fuel
  certify no_alloc
  return x+%x

pub fn run(x:u64)->u64:
  facets no_gc, fuel
  certify no_alloc
  return again(x:)
"#;
    let (beam, versions) = super::lower_with_asm(src).unwrap();
    assert_eq!(versions.len(), 3);
    assert_eq!(versions[2].binding(), Some(("twice", "x0=x4")));
    assert_eq!(beam.matches("certify: no_alloc").count(), 4, "{beam}");
    assert_eq!(beam.matches("facets: no_gc").count(), 4, "{beam}");
    for bad in [
        format!("@export_abi\n{src}"),
        format!("{src}\n@export_abi\n"),
        src.replace("fn twice", "pub fn twice"),
        src.replace("block inline", "block"),
        src.replace(
            "block inline \"add x0, x0, x0\"",
            "block inline \"add x0, x0, x0\" words 0x8b000000",
        ),
        src.replace("again(", "third("),
        src.replace("again(", "run("),
        src.replace("again(x0=x3)", "again()"),
        src.replace("again(x0=x3)", "again(x0=x3,)"),
        src.replace("third(x0=x4)", "third(x3=x4)"),
        src.replace("arm64 bind again", "x86_64 bind again"),
        src.replace("bind again", "bind twice"),
    ] {
        assert!(super::lower_with_asm(&bad).is_err(), "{bad}");
    }
}

#[test]
fn bind_caps_both_instances_and_expanded_rows() {
    let check = |count: usize, blanks: usize| {
        let mut src = String::from(
            "fn twice(x:u64)->u64:\n  unsafe asm arm64 block inline \"add x0, x0, x0\"\n",
        );
        for i in 0..count {
            src.push_str(&format!("  unsafe asm arm64 bind copy{i}(x0=x3)\n"));
        }
        src.push_str(&"\n".repeat(blanks));
        src.push_str("  return x+%x\n");
        extract(super::lines(&src).unwrap()).map(|(rows, _)| rows.len())
    };
    assert!(check(32, 0).is_ok());
    assert!(check(33, 0).unwrap_err().contains("32 register instances"));
    assert!(check(1, 4094).is_ok());
    assert!(check(1, 4095).unwrap_err().contains("4096 rows"));
}
