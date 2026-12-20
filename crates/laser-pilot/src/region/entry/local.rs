//! @ref LLP 0049.017.013.004#the-visit-contract
//! Local procedures occupy ordinary words inside the selected interval.
//! No assembler relocations. The separate decoder resolves each BL.
use super::{Body, Entry, Result, Width, decision, identifier, instruction, iterate, register};

mod bits;
mod effects;
mod group;

// @ref LLP 0049.017.013.011#the-contract
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupWidth {
    Fixed(usize),
    Cases,
}

// @ref LLP 0049.017.013.012#work-and-evidence
pub struct Groups {
    pub widths: Vec<GroupWidth>,
    pub span: usize,
    pub visits: usize,
}

fn limit(s: &str, cap: usize) -> Result<usize> {
    s.parse::<usize>()
        .ok()
        .filter(|n| (1..=cap).contains(n) && n.to_string() == s)
        .ok_or_else(|| format!("expected budget in 1..={cap}"))
}

pub struct Procedure {
    pub name: String,
    pub pc: usize,
    pub inputs: Vec<usize>,
    pub result: usize,
    pub writes: Vec<usize>,
}

fn regs(s: &str, width: Width) -> Result<Vec<usize>> {
    let mut result = Vec::new();
    for word in s.split(',') {
        let (reg, w) = register(word.trim())?;
        if w != width || result.contains(&reg) {
            return Err("expected distinct registers of the indicated width".into());
        }
        result.push(reg);
    }
    Ok(result)
}

fn convention(text: &str) -> Result<Procedure> {
    let bad = "expected proc NAME(wA,wB)->wD clobber xD,...";
    let (binding, scratch) = text.split_once(" clobber ").ok_or(bad)?;
    let (name, rest) = binding.split_once('(').ok_or(bad)?;
    let (args, out) = rest.split_once(")->").ok_or(bad)?;
    let inputs = regs(args, Width::W)?;
    let writes = regs(scratch, Width::X)?;
    let (result, Width::W) = register(out)? else {
        return Err(bad.into());
    };
    if !identifier(name) || !writes.contains(&result) || inputs.len() > 8 {
        return Err(bad.into());
    }
    Ok(Procedure {
        name: name.into(),
        pc: 0,
        inputs,
        result,
        writes,
    })
}

pub fn requested(src: &str) -> bool {
    src.lines().any(|s| {
        s.trim_start().starts_with("proc ")
            || s.trim_start().starts_with("observe ")
            || s.trim_start().starts_with("group ")
    })
}

pub fn parse(src: &str) -> Result<(Entry, Vec<Procedure>)> {
    parse_selection(src, false).map(|(e, p, _)| (e, p))
}

// @ref LLP 0049.017.013.005#revision-for-selection
pub fn parse_selection(src: &str, values: bool) -> Result<(Entry, Vec<Procedure>, Option<Groups>)> {
    if src.len() > 262144 {
        return Err("entry source exceeds 256 KiB".into());
    }
    let mut procs = Vec::<Procedure>::new();
    let mut main = String::new();
    let mut groups = Vec::new();
    let mut budget = None;
    let mut in_body = false;
    let mut observed = false;
    let mut saw_cut = false;
    for (i, line) in src.lines().enumerate() {
        let text = line.split_once("//").map_or(line, |p| p.0).trim();
        saw_cut |= text.starts_with("iterate ");
        if text == "observe values" {
            if observed || in_body || saw_cut || !procs.is_empty() {
                return Err("observe values must appear once before iterate".into());
            }
            observed = true;
        } else if let Some(binding) = text.strip_prefix("budget ") {
            if !values
                || !observed
                || in_body
                || saw_cut
                || !procs.is_empty()
                || !groups.is_empty()
                || budget.is_some()
            {
                return Err("expected one budget after observe values before groups".into());
            }
            let words = binding.split_whitespace().collect::<Vec<_>>();
            let ["span", span, "visits", visits] = words.as_slice() else {
                return Err("expected budget span N visits M".into());
            };
            budget = Some((limit(span, 32)?, limit(visits, 2048)?));
        } else if let Some(binding) = text.strip_prefix("group ") {
            if !values
                || !observed
                || saw_cut
                || in_body
                || !procs.is_empty()
                || groups.len() >= 256
            {
                return Err("expected up to 256 group declarations after observe values".into());
            }
            groups.push(binding);
        } else if let Some(binding) = text.strip_prefix("proc ") {
            let p = convention(binding).map_err(|e| format!("machine line {}: {e}", i + 1))?;
            if in_body || procs.len() == 8 || procs.iter().any(|q| q.name == p.name) {
                return Err("expected 1–8 distinct proc declarations before entry".into());
            }
            procs.push(p);
        } else {
            if text == "entry:" {
                in_body = true;
            }
            main.push_str(line);
        }
        main.push('\n');
    }
    if observed != values {
        return Err("observe values and --observe-values must agree".into());
    }
    let mut body = Body::parse_in(&main, false, None, 0, !groups.is_empty())?;
    if budget.is_some() && groups.is_empty() {
        return Err("budget requires groups".into());
    }
    let (span, visits) = budget.unwrap_or((16, 1024));
    let size = group::headers(&mut body, &groups, span)?.map(|widths| Groups {
        widths,
        span,
        visits,
    });
    let cut = body
        .iterations
        .first()
        .ok_or("local calls need one iteration header")?;
    if (!values && procs.is_empty())
        || body.commute.is_some()
        || (size.is_none() && body.rows.len() > 256)
        || size.is_none()
            && (!cut.keep.is_empty()
                || cut.range.is_some()
                || cut.interval.is_some()
                || cut.carries.iter().any(|(_, rs)| rs.len() != 1))
    {
        return Err("local calls require scalar carries and at most 256 words".into());
    }
    let mut clobber = Vec::new();
    for field in body.declared.split(',').map(str::trim) {
        let r = if field == "nzcv" {
            decision::NZCV
        } else if size.is_some() && field.starts_with('v') {
            32 + super::quad::vector(field)?
        } else {
            let (r, Width::X) = register(field)? else {
                return Err("expected X clobber".into());
            };
            r
        };
        if clobber.contains(&r) {
            return Err("duplicate clobber".into());
        }
        clobber.push(r);
    }
    for proc in &mut procs {
        proc.pc = *body
            .labels
            .get(&proc.name)
            .ok_or("missing procedure label")?;
        if proc.writes.iter().any(|r| !clobber.contains(r)) {
            return Err("procedure writes outside entry clobbers".into());
        }
    }
    procs.sort_by_key(|p| p.pc);
    if procs.first().is_some_and(|p| p.pc <= cut.pc) || procs.windows(2).any(|p| p[0].pc == p[1].pc)
    {
        return Err("procedure bodies need distinct starts after the loop".into());
    }
    let mut words = Vec::new();
    let mut operands = Vec::new();
    for (pc, line) in body.rows.iter().enumerate() {
        if !line.calls.is_empty() {
            return Err(line.error("inline frames unavailable inside local-call entries"));
        }
        let row = line.text.as_str();
        if size.is_some()
            && let Some((bits, op)) =
                bits::read(row, pc, &body.labels).map_err(|e| line.error(&e))?
        {
            words.push(bits);
            operands.push(op);
            continue;
        }
        if values
            && let Some((bits, op)) =
                effects::predicate(row, pc, &body.labels).map_err(|e| line.error(&e))?
        {
            words.push(bits);
            operands.push(if size.is_some() {
                format!(".plain ({op})")
            } else {
                op
            });
            continue;
        }
        if size.is_some()
            && let Some((bits, op)) =
                effects::access(row, pc, &body.labels).map_err(|e| line.error(&e))?
        {
            words.push(bits);
            operands.push(op);
            continue;
        }
        if size.is_some()
            && let Some((bits, op)) = group::vector(row).map_err(|e| line.error(&e))?
        {
            words.push(bits);
            operands.push(op);
            continue;
        }
        let (word, op) = match row {
            "stp x29,x30,[sp,#-16]!" => (0xa9bf7bfd, ".push".into()),
            "mov x29,sp" => (0x910003fd, ".frame".into()),
            "ldp x29,x30,[sp],#16" => (0xa8c17bfd, ".pop".into()),
            _ if row.starts_with("bl ") => {
                let name = row[3..].trim();
                let proc = procs
                    .iter()
                    .find(|p| p.name == name)
                    .ok_or_else(|| line.error("BL needs a declared procedure"))?;
                let displacement = (proc.pc as u32).wrapping_sub(pc as u32);
                (
                    0x94000000 | (displacement & 0x03ffffff),
                    format!(".call {}", proc.pc),
                )
            }
            _ => {
                if let Some(access) = iterate::indexed(row).map_err(|e| line.error(&e))? {
                    (access.word, access.operands)
                } else if let Some(cmp) = decision::parse(row).map_err(|e| line.error(&e))? {
                    (cmp.bits, format!(".basic ({})", cmp.operands))
                } else {
                    let (_, bits, term) =
                        instruction(row, pc, &body.labels).map_err(|e| line.error(&e))?;
                    let op = if term.starts_with(".bound ") {
                        term
                    } else {
                        format!(".basic ({term})")
                    };
                    (bits, op)
                }
            }
        };
        words.push(word);
        let item = if op.starts_with(".basic ")
            || op.starts_with(".bound ")
            || op.starts_with(".indexed ")
        {
            format!(".arm ({op})")
        } else {
            op
        };
        operands.push(if size.is_some() {
            format!(".plain ({item})")
        } else {
            item
        });
    }
    Ok((
        Entry {
            iterations: body.iterations,
            commute: None,
            split_fits: false,
            peak_words: words.len(),
            path_steps: 0,
            name: body.name.into(),
            align: body.align,
            clobber,
            words,
            operands,
            stores: Vec::new(),
        },
        procs,
        size,
    ))
}
