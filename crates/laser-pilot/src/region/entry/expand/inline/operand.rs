//! @ref LLP 0049.019.005#revision-for-direct-operands — authored
//! roles matter even when two programs have identical machine words.
use super::{Bindings, Connection, Helper, Result, Results, register, result::Capture};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Direct<'a> {
    pub exit: Option<super::exit::Exit<'a>>,
    pub inputs: Vec<Connection<'a>>,
    output: Option<u128>,
}

impl Direct<'_> {
    pub fn check(&self, reads: u128, writes: u128) -> Result<()> {
        if self.output.is_some_and(|slot| writes & slot == 0) {
            return Err("instruction did not write its declared result".into());
        }
        for c in &self.inputs {
            if reads & c.slot == 0 {
                return Err(format!(
                    "instruction did not read result {} at {}",
                    c.name, c.parameter
                ));
            }
        }
        Ok(())
    }
}

// Number of explicit destination registers before the sources. The
// writeback base is a source too. An implicit destination read cannot
// stand in for an authored source. New forms must opt into these rules.
fn outputs(op: &str) -> Result<usize> {
    match op {
        "br" | "cbz" | "cbnz" | "cmp" | "ccmp" | "tst" | "stp" | "str" | "stur" => Ok(0),
        "ldp" => Ok(2),
        "adr" | "add" | "sub" | "adds" | "subs" | "csel" | "csneg" | "cset" | "cinc" | "mov"
        | "movz" | "movk" | "movn" | "and" | "orr" | "eor" | "bic" | "lsr" | "lsl" | "clz"
        | "ldr" | "ldrb" | "ldur" | "dup" | "ins" | "fmov" | "addp" | "addv" | "trn1" | "trn2"
        | "movi" | "mla" | "ext" | "sxtl" | "sxtl2" | "umov" | "neg" | "ubfx" | "tbl"
        | "uaddlp" | "cmhi" | "cmhs" => Ok(1),
        _ => Err(format!("no instruction result roles for {op}")),
    }
}

pub(in super::super) struct Operands<'b, 'a> {
    pub direct: Direct<'a>,
    op: &'a str,
    line: usize,
    count: usize,
    ambiguous: bool,
    results: &'b mut Results<'a>,
}

impl<'b, 'a> Operands<'b, 'a> {
    pub fn new(text: &'a str, line: usize, results: &'b mut Results<'a>) -> Self {
        Self {
            direct: Direct::default(),
            op: text.split_whitespace().next().unwrap_or(""),
            line,
            count: 0,
            ambiguous: false,
            results,
        }
    }

    // Called only at a register token, before substitution. Never visit
    // branch labels, immediates, condition codes or arrangement suffixes.
    pub fn resolve<'s>(&mut self, key: &str, ordinary: Option<&'s str>) -> Result<Option<&'s str>>
    where
        'a: 's,
    {
        let index = self.count;
        let role = ["register 1", "register 2", "register 3", "register 4"]
            .get(index)
            .copied()
            .unwrap_or("extra register");
        if let Some(dep) = self.results.take(key, role, self.line)? {
            if index < outputs(self.op)? || index >= 4 {
                return Err(format!("result {key} must be an explicit input register"));
            }
            self.count += 1;
            self.direct.inputs.push(dep);
            return Ok(Some(dep.register));
        }
        if let Some(reg) = ordinary {
            if register(reg).is_some() || matches!(reg, "xzr" | "wzr") {
                self.count += 1;
            } else if reg.starts_with(['x', 'w', 's', 'd', 'q', 'v'])
                && reg.len() > 1
                && reg[1..].bytes().all(|b| b.is_ascii_digit())
            {
                self.ambiguous = true;
            }
        }
        Ok(ordinary)
    }

    // Define after resolving the inputs, so a name cannot read itself.
    pub fn finish(
        mut self,
        key: Option<&'a str>,
        row: &'a str,
        regs: &Bindings<'a>,
        values: &super::Constants,
        defs: &BTreeMap<&str, Helper>,
        top: bool,
        pc: usize,
    ) -> Result<Direct<'a>> {
        if self.ambiguous && (key.is_some() || !self.direct.inputs.is_empty()) {
            return Err("expected canonical register spelling in a connected instruction".into());
        }
        if let Some(name) = key {
            self.results.check_name(name, regs, values, defs)?;
            if outputs(self.op)? == 0 || row.ends_with(':') {
                return Err("expected explicit instruction destination".into());
            }
            let args = row
                .split_once(char::is_whitespace)
                .ok_or("missing destination")?
                .1
                .trim_start();
            let operand = args.split(',').next().unwrap_or("").trim();
            if matches!(self.op, "movk" | "ins") || operand.contains('[') {
                return Err(
                    "partial instruction result needs a complete inline out definition".into(),
                );
            }
            let dst = operand.split('.').next().unwrap_or("");
            let reg = regs
                .get(dst)
                .copied()
                .or_else(|| top.then_some(dst))
                .ok_or("unknown result destination")?;
            let (vector, index) = register(reg).ok_or("expected register destination")?;
            self.direct.output = Some(1u128 << (index + if vector { 32 } else { 0 }));
            self.results.define(
                Capture {
                    name,
                    field: "register 1",
                    reusable: false,
                },
                reg,
                self.line,
                pc,
                pc,
            )?;
        }
        Ok(self.direct)
    }
}

// Indexed actuals are resolved only at the entry. Reuse the same
// register validator for preserved slots and class limits as literals.
pub(super) fn indexed(arg: &str, values: &super::Constants) -> Result<Option<&'static str>> {
    let Some((class, rest)) = arg.split_once('[') else {
        return Ok(None);
    };
    let Some(key) = rest.strip_suffix(']') else {
        return Err("expected register[iteration]".into());
    };
    let n = values
        .get(key)
        .ok_or("expected current iteration as register index")?;
    const BANKS: [&str; 6] = ["x", "w", "v", "q", "d", "s"];
    static NAMES: std::sync::LazyLock<[[String; 32]; 6]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|bank| std::array::from_fn(|i| format!("{}{i}", BANKS[bank])))
    });
    let bank = BANKS
        .iter()
        .position(|&b| b == class)
        .ok_or("invalid indexed register class")?;
    let reg = usize::try_from(*n)
        .ok()
        .and_then(|i| NAMES[bank].get(i))
        .ok_or_else(|| format!("invalid indexed register {class}{n}"))?;
    Ok(Some(reg))
}
