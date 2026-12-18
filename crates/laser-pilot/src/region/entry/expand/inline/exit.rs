//! @ref LLP 0049.017.010.002#passing-exits-to-machine-helpers
//! The outer call names an entry label. Nested calls can only forward
//! that name. Never substitute a register or a string in target position.
use super::super::Labels;
use super::{Bindings, Line, Operands, Result, name_ok};

#[derive(Clone, Copy)]
pub struct Exit<'a> {
    target: &'a str,
    fixed: u32,
    pub conditional: bool,
}

// Check every instantiated arm. A misspelled or unforwarded argument
// must not disappear just because another port targets the same label.
#[derive(Default)]
pub(super) struct Targets<'a>(std::collections::BTreeMap<&'a str, (&'a str, bool)>);

impl<'a> Targets<'a> {
    pub fn bind(&mut self, name: &'a str, outer: Option<&mut Self>, arg: &'a str) -> Result<()> {
        let target = match outer {
            Some(names) => names
                .use_target(arg)
                .ok_or_else(|| format!("expected forwarded label parameter, got {arg}"))?,
            None if (arg == "entry" || name_ok(arg)) && arg.len() <= 64 => arg,
            None => return Err(format!("invalid label argument {arg}")),
        };
        self.0.insert(name, (target, false));
        Ok(())
    }

    fn use_target(&mut self, key: &str) -> Option<&'a str> {
        let (name, used) = self.0.get_mut(key)?;
        *used = true;
        Some(*name)
    }

    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    pub fn finish(&self) -> Result<()> {
        for (key, (_, used)) in &self.0 {
            if !used {
                return Err(format!("unused label parameter {key}"));
            }
        }
        Ok(())
    }
}

// The instruction decoder supplies the destination. Check the other
// bits against what the caller requested, including W/X and polarity.
fn opcode(op: &str) -> Option<u32> {
    let cond = match op {
        "b" => return Some(0x14000000),
        "cbz" => return Some(0x34000000),
        "cbnz" => return Some(0x35000000),
        "b.eq" => 0,
        "b.ne" => 1,
        "b.hs" => 2,
        "b.lo" => 3,
        "b.hi" => 8,
        "b.ls" => 9,
        "b.ge" => 10,
        "b.lt" => 11,
        "b.gt" => 12,
        "b.le" => 13,
        _ => return None,
    };
    Some(0x54000000 | cond)
}

pub(super) fn branch(op: &str) -> bool {
    opcode(op).is_some()
}

pub(super) fn expand<'a>(
    text: &str,
    regs: &Bindings,
    exits: &mut Targets<'a>,
    operands: &mut Operands<'_, 'a>,
) -> Result<String> {
    let (op, args) = text
        .split_once(char::is_whitespace)
        .ok_or("expected exit operands")?;
    let mut fixed = opcode(op).ok_or("expected inline branch")?;
    let (prefix, key) = if matches!(op, "cbz" | "cbnz") {
        let (source, key) = args
            .split_once(',')
            .ok_or("expected register, label parameter")?;
        let source = source.trim();
        let reg = operands
            .resolve(source, regs.get(source).copied())?
            .ok_or_else(|| format!("unbound inline branch register {source}"))?;
        let Some((false, index)) = super::register(reg) else {
            return Err("expected scalar inline branch register".into());
        };
        fixed |= (u32::from(reg.starts_with('x')) << 31) | index;
        (format!("{op} {reg},"), key)
    } else {
        (format!("{op} "), args)
    };
    let target = exits.use_target(key.trim()).ok_or_else(|| {
        format!("expected straight-line instruction or branch to label parameter, got {key}")
    })?;
    operands.direct.exit = Some(Exit {
        target,
        conditional: op != "b",
        fixed,
    });
    Ok(format!("{prefix}{target}"))
}

impl Line<'_> {
    // The scalar reader and the inspector both check the actual operation.
    // Equality of successor addresses cannot distinguish a taken branch
    // from fallthrough when its destination is the following word.
    pub fn check_exit(
        &self,
        labels: &Labels,
        decoded: Option<(usize, bool)>,
        word: u32,
    ) -> Result<()> {
        if self.calls.is_empty() {
            return Ok(());
        }
        match (self.direct.exit, decoded) {
            (None, None) => Ok(()),
            (Some(exit), Some((pc, conditional)))
                if exit.conditional == conditional
                    && labels.get(exit.target) == Some(&pc)
                    && word & (if conditional { 0xff00001f } else { 0xfc000000 }) == exit.fixed =>
            {
                Ok(())
            }
            _ => {
                Err(self
                    .error("inline exit differs from declared destination, predicate or register"))
            }
        }
    }
}
