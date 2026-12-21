//! @ref LLP 0049.019.001#evidence — preserve authored operands separately
//! from encoded words. Both must agree with the independent Lean decoder.
use super::isa::{Layout, Logic, Mode, Op, Test, Width};
use super::{Labels, Result, identifier, isa, register};

mod decision;
mod iterate;
pub mod local;
mod quad;
pub use iterate::Iteration;
pub struct Entry {
    pub iterations: Vec<Iteration>,
    pub commute: Option<(String, usize)>,
    pub split_fits: bool,
    pub peak_words: usize,
    pub path_steps: usize,
    pub name: String,
    pub align: u32,
    pub clobber: Vec<usize>,
    pub words: Vec<u32>,
    pub operands: Vec<String>,
    pub stores: Vec<(usize, usize)>,
}

// These are constructors of the closed instruction type in entry/model.lean.
// No source text, names or labels enter the proof or the assembler.
fn operands(op: Op, word: bool) -> Result<String> {
    Ok(match op {
        Op::Ret => ".ret".into(),
        Op::Branch(Test::Always, to) => format!(".jump {to}"),
        Op::Branch(Test::Zero(a, Width::W, zero), to) => format!(".test {a} {zero} {to}"),
        Op::Move(d, k) => format!(".imm {word} {d} {k}"),
        Op::AddImm(d, a, k) => format!(".offset {word} .plus {d} {a} {k}"),
        Op::Sub(d, a, k, false) => format!(".offset {word} .minus {d} {a} {k}"),
        Op::Add(d, a, b, 0) => format!(".binary {word} .plus {d} {a} {b}"),
        Op::Bits(kind, Width::X, d, a, b) => {
            let f = match kind {
                Logic::Or => "bor",
                Logic::And => "band",
                Logic::Xor => "bxor",
                Logic::Bic => return Err("bic outside public entry subset".into()),
            };
            format!(".binary {word} .{f} {d} {a} {b}")
        }
        Op::Memory(m)
            if matches!(m.mode, Mode::Offset)
                && matches!(m.layout, Layout::Plain(None))
                && m.bytes == 4
                && m.delta >= 0
                && m.delta % 4 == 0 =>
        {
            format!(".mem {} {} {} {}", m.load, m.a, m.base, m.delta / 4)
        }
        _ => return Err("instruction outside public entry subset".into()),
    })
}

// @ref LLP 0049.019.002#experiment — the public procedure admits
// both sizes of ordinary data operations. Preserve the closed region
// reader for X operands and reuse its immediate and shift restrictions.
// The sf bit selects the size of exactly these forms.
fn instruction(row: &str, pc: usize, labels: &Labels) -> Result<(Option<Op>, u32, String)> {
    let normalized = row.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let row = normalized.as_str();
    let (name, rest) = row.split_once(' ').unwrap_or((row, ""));
    let mut canonical = String::new();
    let mut word = false;
    if matches!(name, "mov" | "add" | "sub" | "and" | "orr" | "eor") {
        let args = rest.split(',').map(str::trim).collect::<Vec<_>>();
        let (dst, width) = register(args[0])?;
        if width == Width::Q {
            return Err("entry expects W or X operands".into());
        }
        word = width == Width::W;
        let reg = |s: &str| {
            let (r, w) = register(s)?;
            if w != width {
                return Err("expected same-width data registers".to_string());
            }
            Ok(r)
        };
        // @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
        // Match a vector difference with a scalar tail. Keep shifts
        // and the flag-setting form outside this register operation.
        if let ("sub", [_, lhs, rhs]) = (name, args.as_slice())
            && !rhs.starts_with('#')
        {
            let (a, b) = (reg(lhs)?, reg(rhs)?);
            let base = if word { 0x4b000000 } else { 0xcb000000 };
            return Ok((
                None,
                base | (b as u32) << 16 | (a as u32) << 5 | dst as u32,
                format!(".binary {word} .minus {dst} {a} {b}"),
            ));
        }
        if let ("mov", [_, src]) = (name, args.as_slice())
            && !src.starts_with('#')
        {
            let src = reg(src)?;
            // ORR with the zero register, no shift. Register 31 cannot
            // be selected by an author, including as an address.
            let bits = if word { 0x2a0003e0 } else { 0xaa0003e0 };
            return Ok((
                None,
                bits | (src as u32) << 16 | dst as u32,
                format!(".copy {word} {dst} {src}"),
            ));
        }
        {
            canonical = format!("{name} x{dst}");
            for arg in args.iter().skip(1) {
                canonical.push(',');
                if arg.starts_with('#') || arg.starts_with("lsl ") {
                    canonical.push_str(arg);
                } else {
                    canonical.push_str(&format!("x{}", reg(arg)?));
                }
            }
        }
    }
    let (op, bits) = isa::parse(
        if canonical.is_empty() {
            row
        } else {
            &canonical
        },
        pc,
        labels,
    )?;
    let authored = if let Op::Branch(Test::Bit(isa::C, hs), to) = op {
        format!(".bound {} {to}", !hs)
    } else {
        operands(op, word)?
    };
    Ok((
        Some(op),
        if word { bits & 0x7fff_ffff } else { bits },
        authored,
    ))
}

// @ref LLP 0049.019.003#revision — one physical layout for inspection
// and proof. A proof request must still reject unsupported source.
mod expand;
mod place;
pub use place::Placement;
pub mod inspect;

struct Body<'a> {
    iterations: Vec<Iteration>,
    commute: Option<(&'a str, usize)>,
    name: &'a str,
    align: u32,
    declared: &'a str,
    rows: Vec<expand::Line<'a>>,
    labels: Labels,
    padding: Vec<usize>,
    placements: Vec<Placement<'a>>,
    choices: Vec<(usize, bool)>,
}
impl<'a> Body<'a> {
    fn parse(src: &'a str, inspect: bool) -> Result<Self> {
        Self::parse_in(src, inspect, None, 0, false)
    }

    fn parse_in(
        src: &'a str,
        inspect: bool,
        module: Option<&'a laser_ir::IrModule>,
        variant: usize, grouped: bool,
    ) -> Result<Self> {
        let (body, registers) = Self::parse_procedure(src, inspect, module, variant, grouped)?;
        if registers.is_some() {
            return Err("private registers require standalone entry inspection".into());
        }
        Ok(body)
    }

    // @ref LLP 0049.017.014#register-returns — only the standalone
    // inspector may consume the separate physical calling convention.
    fn parse_procedure(
        src: &'a str,
        inspect: bool,
        module: Option<&'a laser_ir::IrModule>,
        variant: usize, grouped: bool,
    ) -> Result<(Self, Option<&'a str>)> {
        if src.len() > 262144 {
            return Err("entry source exceeds 256 KiB".into());
        }
        let mut lines = src.lines().enumerate().filter_map(|(i, s)| {
            let s = s.split_once("//").map_or(s, |(s, _)| s).trim_end();
            (!s.is_empty()).then_some((i + 1, s))
        });
        let head = lines
            .next()
            .and_then(|(_, s)| s.trim_start().strip_suffix(':'))
            .unwrap_or("");
        let fields = head.split_whitespace().collect::<Vec<_>>();
        let ["machine", "arm64", name, "abi", "align", n] = fields.as_slice() else {
            return Err("expected machine arm64 NAME abi align BYTES:".into());
        };
        let align = n
            .parse::<u32>()
            .ok()
            .filter(|v| (4..=64).contains(v) && v.is_power_of_two())
            .ok_or("entry alignment must be a power of two from 4 through 64")?;
        if !identifier(name) {
            return Err("invalid machine entry name".into());
        }
        let declared = lines
            .next()
            .and_then(|(_, s)| s.trim_start().strip_prefix("clobber "))
            .ok_or("expected clobber xN, ...")?;
        let mut lines = lines.peekable();
        let registers = lines.next_if(|(_, s)| s.trim_start().starts_with("registers "))
            .map(|(_, s)| s.trim_start()["registers ".len()..].trim());
        // @ref LLP 0049.017.012.002#revision-for-range-selection
        let mut commute = None;
        if let Some((line, row)) =
            lines.next_if(|(_, s)| s.trim_start().starts_with("commute "))
        {
            if inspect {
                return Err("commute requires a bound export, use build --prove-asm --machine-entry".into());
            }
            let bad = || format!("machine line {line}: expected commute VIEW range N");
            let parts = row.split_whitespace().collect::<Vec<_>>();
            let ["commute", view, "range", n] = parts.as_slice() else { return Err(bad()); };
            let number = n.parse::<usize>().ok()
                .filter(|k| (1..=256).contains(k) && k.to_string() == *n && identifier(view))
                .ok_or_else(bad)?;
            commute = Some((*view, number));
        }
        let mut declarations = Vec::new();
        if !inspect {
            while let Some(row) = lines.next_if(|(_, s)| s.trim_start().starts_with("iterate ")) {
                if declarations.len() == 256 {
                    return Err("too many iteration headers".into());
                }
                declarations.push(row);
            }
        }
        let mut placements = Vec::new();
        while let Some((line, text)) = lines.next_if(|(_, s)| s.trim_start().starts_with("place "))
        {
            if placements.is_empty()
                && let Some(m) = module
            {
                if m.has_errors() {
                    return Err("record placement requires an error-free K module".into());
                }
                m.validate_record_slots()?;
            }
            let placement = Placement::bind(module, name, &text.trim_start()[6..])
                .map_err(|e| format!("machine line {line}: {e}"))?;
            if placements
                .iter()
                .any(|p: &Placement| p.index == placement.index)
            {
                return Err(format!(
                    "machine line {line}: duplicate placement of {}",
                    placement.parameter
                ));
            }
            placements.push(placement);
        }
        let mut labels = Labels::new();
        let mut rows = Vec::new();
        let mut padding = Vec::new();
        // @ref LLP 0049.017.013.003#inside-an-ordinary-selected-procedure
        let max = if inspect { 4096 } else if !grouped && declarations.is_empty() { 256 } else { 1024 };
        let mut positions = Vec::new();
        let mut choices = Vec::new();
        for mut raw in expand::prepare(lines, max, &placements, variant, &mut choices)? {
            expand::layout(&mut raw, &positions)?;
            positions.push(rows.len());
            let line = raw.line;
            let row = raw.text.as_str();
            // @ref LLP 0049.019.005#revision — a helper instruction must
            // never turn into a label or padding and lose its frame.
            if !raw.calls.is_empty() && (row.ends_with(':') || row.starts_with("align ")) {
                return Err(raw.error("inline helper cannot introduce layout"));
            }
            if let Some(label) = row.strip_suffix(':') {
                if labels.insert(label.into(), rows.len()).is_some() {
                    return Err(format!("line {line}: invalid or repeated entry label"));
                }
            } else if let Some(n) = row.strip_prefix("align ") {
                if !inspect {
                    return Err("internal alignment requires entry inspection".into());
                }
                let n = n
                    .parse::<u32>()
                    .ok()
                    .filter(|&n| (4..=align).contains(&n) && n.is_power_of_two())
                    .ok_or_else(|| format!("line {line}: alignment must divide entry alignment"))?;
                while rows.len() % (n as usize / 4) != 0 {
                    padding.push(rows.len());
                    rows.push(expand::Line {
                        line,
                        text: "nop".into(),
                        at: raw.at,
                        calls: vec![],
                        direct: Default::default(),
                        layout_arm: false,
                    });
                }
            } else {
                rows.push(raw);
            }
            if rows.len() > max {
                return Err(format!("expected 1–{max} instructions including alignment"));
            }
        }
        if !inspect && !choices.is_empty() {
            return Err("layout conditions require inspection of all variants".into());
        }
        let n = rows.len();
        if !(1..=max).contains(&n)
            || labels.get("entry") != Some(&0)
            || labels.values().any(|&p| p == n)
        {
            return Err(format!(
                "expected entry: at start, 1–{max} instructions, no trailing labels"
            ));
        }
        let mut remaining = 262144usize;
        for row in &mut rows {
            if let Some((var, _)) = row.at
                && (labels.contains_key(var)
                    || labels
                        .range(format!("{var}[")..)
                        .next()
                        .is_some_and(|(label, _)| label.starts_with(&format!("{var}["))))
            {
                return Err(format!("iteration shadows machine label {var}"));
            }
            row.resolve(&labels, &placements)?;
            remaining = remaining
                .checked_sub(row.text.len() + 1)
                .ok_or("resolved entry exceeds 256 KiB")?;
        }
        let iterations = declarations
            .into_iter()
            .map(|(line, s)| {
                Iteration::parse(s, &labels).map_err(|e| format!("machine line {line}: {e}"))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((Self {
            iterations,
            commute,
            name,
            align,
            declared,
            rows,
            labels,
            padding,
            placements,
            choices,
        }, registers))
    }
}

// @ref LLP 0049.017.010.002#physical-order-of-continuations
// A taken branch is always edge zero, even if it names the next
// instruction. Result checking needs that distinction at helper exits.
struct Step {
    flags: decision::Action,
    writes: u128,
    edges: [usize; 2],
    len: usize,
}

impl Step {
    fn successors(&self) -> &[usize] {
        &self.edges[..self.len]
    }
}

// Mirror the Lean walk. A completed suffix costs its full length on
// every revisit. Only a return to the active path constitutes a cycle.
fn check_paths(rows: &[expand::Line], graph: &[Step], cuts: &[Iteration]) -> Result<(bool,usize,usize)> {
    let mut seen = vec![false; graph.len()];
    let mut active = vec![false; graph.len()];
    // @ref LLP 0049.017.012.000#width-and-reachability
    // @ref LLP 0049.017.012.000#independently-checked-labels
    // Discover each root through a reachable edge. Never seed a disconnected
    // cycle. Repeated paths within a block still pay their full cost.
    let mut header = vec![false; graph.len()];
    for cut in cuts {
        let slot = header
            .get_mut(cut.pc)
            .ok_or("iteration label past last instruction")?;
        if *slot {
            return Err(rows[cut.pc].error("duplicate iteration header"));
        }
        *slot = true;
    }
    let mut roots = vec![0];
    let mut pending = Vec::new();
    let mut budget = 1024usize;
    // @ref LLP 0049.017.012.000#pure-conditional-values
    // Both arms of a select have the same physical successors and flag
    // lifetime. Accumulate their old cost without cloning the walk.
    let mut split = Some(budget);
    // @ref LLP 0049.017.013.003#revision-before-the-trial
    // A join reached from two cuts belongs to both fragments. Inside
    // one fragment we count a PC once but still charge every visit.
    let mut origin = vec![usize::MAX; graph.len()];
    let mut peak = 0;
    while let Some(root) = roots.pop() {
        let mut size = 0;
        pending.push((root, false, decision::State::Missing, 1usize));
        while let Some((pc, leaving, flags, weight)) = pending.pop() {
            if leaving {
                active[pc] = false;
                continue;
            }
            if active[pc] {
                return Err(rows[pc].error("cycle in public entry"));
            }
            budget = budget
                .checked_sub(1)
                .ok_or("entry exceeds 1024 path steps")?;
            split = split.and_then(|left| left.checked_sub(weight));
            if cuts.is_empty() && split.is_none() {
                return Err("entry exceeds 1024 path steps".into());
            }
            if origin[pc] != root {
                origin[pc] = root;
                size += 1;
                if size > 256 {
                    return Err(rows[pc].error("fragment exceeds 256 instructions"));
                }
                peak = peak.max(size);
            }
            seen[pc] = true;
            active[pc] = true;
            pending.push((pc, true, flags, weight));
            let step = &graph[pc];
            let (flags, copies) = flags.enter(&rows[pc], step.flags)?;
            for (ordinal, &to) in step.successors().iter().enumerate().rev() {
                let next = flags.leave(&rows[pc], ordinal == 0)?;
                if to >= graph.len() {
                    return Err(rows[pc].error("entry falls through or branches outside"));
                }
                if header[to] {
                    if !seen[to] {
                        seen[to] = true;
                        roots.push(to);
                    }
                } else {
                    pending.push((to, false, next, weight.saturating_mul(copies)));
                }
            }
        }
    }
    if let Some(cut) = cuts.iter().find(|cut| !seen[cut.pc]) {
        return Err(rows[cut.pc].error("unreachable iteration header"));
    }
    if let Some(pc) = seen.iter().position(|&s| !s) {
        return Err(rows[pc].error("unreachable instruction"));
    }
    Ok((split.is_some(),peak,1024-budget))
}

impl Entry {
    pub fn uses_blocks(&self) -> bool {
        matches!(self.iterations.as_slice(), [cut] if cut.interval.is_some())
            || self.iterations.len() > 1
    }
    pub fn parse(src: &str) -> Result<Self> {
        Self::parse_in(src, None)
    }
    fn parse_in(src: &str, module: Option<&laser_ir::IrModule>) -> Result<Self> {
        Self::encode_body(&Body::parse_in(src, false, module, 0, false)?)
    }

    // @ref LLP 0050.001.008#checking-both-choices — the inspector can
    // compare a closed expansion without admitting it to public builds.
    fn encode_body(body: &Body<'_>) -> Result<Self> {
        Self::encode_for_view(body, None)
    }

    // Counted entries accept one view. Its register is the position
    // of the argument, since every preceding argument is one scalar.
    // Lean independently reconstructs the root from the decoded address.
    pub fn parse_for_export(src: &str, module: &laser_ir::IrModule) -> Result<Self> {
        let [f] = module.functions.as_slice() else {
            return Err("expected one K function".into());
        };
        let mut root = None;
        for (slot, id) in f.params.iter().enumerate() {
            match f.locals[id.0 as usize].ty {
                laser_ir::Ty::Scalar(laser_ir::ScalarTy::U32) => {}
                laser_ir::Ty::Slice { .. } if root.is_none() && slot < 8 => root = Some(slot),
                _ => {
                    root = None;
                    break;
                }
            }
        }
        Self::encode_for_view(&Body::parse(src, false)?, root)
    }

    fn encode_for_view(body: &Body<'_>, root: Option<usize>) -> Result<Self> {
        let Body {
            name,
            align,
            declared,
            rows,
            labels,
            ..
        } = body;
        let max = if body.iterations.is_empty() { 256 } else { 1024 };
        if rows.len() > max || !body.padding.is_empty() {
            return Err("outside scalar entry limits".into());
        }
        let n = rows.len();
        let mut clobber = Vec::new();
        for r in declared.split(',') {
            if r.trim() == "nzcv" {
                if clobber.contains(&decision::NZCV) {
                    return Err("duplicate nzcv clobber".into());
                }
                clobber.push(decision::NZCV);
                continue;
            }
            if !body.iterations.is_empty() && r.trim().starts_with('v') {
                let v = 32 + quad::vector(r.trim())?;
                if clobber.contains(&v) {
                    return Err("duplicate vector clobber".into());
                }
                clobber.push(v);
                continue;
            }
            let (reg, width) = register(r.trim())?;
            if width != Width::X || clobber.contains(&reg) {
                return Err("expected distinct x0..x15 clobbers".into());
            }
            clobber.push(reg);
        }
        let mut words = Vec::new();
        let mut authored = Vec::new();
        let mut stores = Vec::new();
        let mut helpers = expand::FrameCheck::default();
        let mut graph = Vec::with_capacity(n);
        for (pc, raw) in rows.iter().enumerate() {
            let line = raw.line;
            let row = raw.text.as_str();
            let err = |e: String| raw.error(&e);
            if !clobber.contains(&decision::NZCV) && raw.calls.iter().any(|site| site.entering()) {
                return Err(err(
                    "inline flags require entry inspection or explicit nzcv clobber".into(),
                ));
            }
            let vector = if !body.iterations.is_empty() {
                quad::parse(row).map_err(err)?
            } else {
                None
            };
            let indexed = if !body.iterations.is_empty() && vector.is_none() {
                iterate::indexed(row).map_err(err)?
            } else {
                None
            };
            let mut flags = decision::Action::Preserve;
            let (op, word, operands, reads, writes, store) = if let Some(v) = vector {
                if v.writes & !clobber.iter().fold(0u128, |bits, &i| bits | (1 << i)) != 0 {
                    return Err(err(
                        "missing clobber for four-word instruction destination".into()
                    ));
                }
                // A helper needs stores authority on the original
                // view, even when the physical address is temporary.
                let store = if v.store {
                    Some(root.ok_or_else(|| err("vector store needs a bound view".into()))?)
                } else { None };
                (None, v.word, v.operands, v.reads, v.writes, store)
            } else if let Some(i) = indexed {
                (
                    None,
                    i.word,
                    i.operands,
                    u128::from(i.reads),
                    u128::from(i.writes),
                    i.store,
                )
            } else if let Some(choice) = decision::parse(row).map_err(err)? {
                if !clobber.contains(&decision::NZCV) {
                    return Err(err("comparison and select require clobber nzcv".into()));
                }
                flags = match (
                    choice.reads & decision::FLAGS != 0,
                    choice.writes & decision::FLAGS != 0,
                ) {
                    (true, false) => decision::Action::Select,
                    (false, true) if choice.bound_input => decision::Action::Threshold,
                    (false, true) => decision::Action::Compare,
                    _ => return Err(err("unexpected nzcv effects".into())),
                };
                let mut operands = choice.operands;
                if !body.iterations.is_empty() {
                    operands = format!(".basic ({operands})")
                }
                (
                    None,
                    choice.bits,
                    operands,
                    choice.reads,
                    choice.writes,
                    None,
                )
            } else {
                let (op, word, mut operands) = instruction(row, pc, labels).map_err(err)?;
                let limit = matches!(op, Some(Op::Branch(Test::Bit(isa::C, _), _)));
                if limit {
                    flags = decision::Action::Guard;
                    if body.iterations.is_empty() || !clobber.contains(&decision::NZCV) {
                        return Err(err(
                            "unsigned guard requires iterate and explicit nzcv".into()
                        ));
                    }
                } else if !body.iterations.is_empty() {
                    operands = format!(".basic ({operands})");
                }
                let (reads, writes) = match op {
                    Some(op) => super::flow::effects(op, 0),
                    // Synthetic SUB and MOV both read Rm. Only MOV
                    // encodes the zero register in Rn.
                    None => {
                        let rn = word >> 5 & 31;
                        let reads = (1 << (word >> 16 & 31)) | if rn == 31 { 0 } else { 1 << rn };
                        (reads, 1 << (word & 31))
                    }
                };
                let store = match op {
                    Some(Op::Memory(m)) if !m.load => Some(m.base),
                    _ => None,
                };
                (
                    op,
                    word,
                    operands,
                    if limit {
                        decision::FLAGS
                    } else {
                        u128::from(reads)
                    },
                    u128::from(writes),
                    store,
                )
            };
            raw.direct.check(reads, writes).map_err(err)?;
            if !raw.calls.is_empty() {
                if matches!(op, Some(Op::Ret)) {
                    return Err(err("control transfer in inline helper".into()));
                }
                let branch = match op {
                    Some(Op::Branch(test, to)) => Some((to, !matches!(test, Test::Always))),
                    _ => None,
                };
                raw.check_exit(labels, branch, word)?;
                let bases = store.map_or(0, |a| 1 << a);
                helpers
                    .step(
                        &raw.calls,
                        branch.is_some(),
                        expand::Use {
                            reads,
                            writes,
                            stores: bases,
                        },
                    )
                    .map_err(err)?;
            }
            if let Some(base) = store {
                stores.push((line, base));
            }
            authored.push(operands);
            words.push(word);
            // Scalar entries have at most two successors. Store them
            // inline so we need no per-instruction allocation.
            let mut edges = [0; 2];
            let mut len = 0;
            if let Some(Op::Branch(_, to)) = op {
                edges[len] = to;
                len += 1;
            }
            if !matches!(op, Some(Op::Ret | Op::Branch(Test::Always, _))) {
                edges[len] = pc + 1;
                len += 1;
            }
            graph.push(Step {
                flags,
                writes,
                edges,
                len,
            });
        }
        helpers.finish()?;
        let (split_fits,peak_words,path_steps) = check_paths(rows, &graph, &body.iterations)?;
        expand::check_results(rows, graph.iter().map(|s| (s.writes, s.successors())))?;
        Ok(Self {
            iterations: body.iterations.clone(),
            commute: body.commute.map(|(name,n)| (name.into(),n)),
            split_fits,
            peak_words,
            path_steps,
            name: name.to_string(),
            align: *align,
            clobber,
            words,
            operands: authored,
            stores,
        })
    }
}
