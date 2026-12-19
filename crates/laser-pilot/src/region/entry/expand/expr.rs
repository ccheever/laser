//! @ref LLP 0049.019.004#writing-the-blocks — evaluate after layout.
//! Only differences of local addresses may escape as integer constants.
use super::{Labels, Placement, Result};
use std::collections::BTreeMap;
pub(super) type Constants<'a> = BTreeMap<&'a str, i64>;

#[derive(Clone, Copy)]
enum Value {
    Number(i64),
    Address(i64),
}

impl Value {
    fn number(self) -> Result<i64> {
        match self {
            Self::Number(n) => Ok(n),
            _ => Err("expected a label difference, saw a single address".into()),
        }
    }

    fn apply(self, op: &str, rhs: Self) -> Result<Self> {
        use Value::*;
        if let (Address(a), "-", Address(b)) = (self, op, rhs) {
            return Ok(Number(a - b));
        }
        let (a, b) = (self.number()?, rhs.number()?);
        let result = match op {
            "+" => a.checked_add(b),
            "-" => a.checked_sub(b),
            "*" => a.checked_mul(b),
            "<<" if (0..64).contains(&b) => i64::try_from(i128::from(a) << b).ok(),
            _ => None,
        };
        result
            .map(Number)
            .ok_or("overflow or invalid shift in machine constant".into())
    }
}

struct Expr<'a> {
    places: &'a [Placement<'a>],
    rest: &'a str,
    index: Option<(&'a str, u32)>,
    labels: &'a Labels,
    constants: Option<&'a Constants<'a>>,
}

impl Expr<'_> {
    fn take(&mut self, token: &str) -> bool {
        self.rest = self.rest.trim_start();
        if let Some(tail) = self.rest.strip_prefix(token) {
            self.rest = tail;
            true
        } else {
            false
        }
    }

    fn stride(&mut self) -> Result<Value> {
        let (args, tail) = self
            .rest
            .split_once(')')
            .ok_or("expected stride(family,end)")?;
        self.rest = tail;
        let (name, end) = args.split_once(',').ok_or("expected stride(family,end)")?;
        let mut pcs = super::family(self.labels, name.trim())?;
        pcs.push(
            *self
                .labels
                .get(end.trim())
                .ok_or("unknown stride end label")?,
        );
        let step = pcs[1].checked_sub(pcs[0]).ok_or("reversed label stride")?;
        if step == 0 || pcs.windows(2).any(|w| w[0] + step != w[1]) {
            return Err("nonuniform label stride through end label".into());
        }
        Ok(Value::Number((4 * step) as i64))
    }

    fn parse(&mut self, min: u32, depth: usize) -> Result<Value> {
        if depth > 32 {
            return Err("machine expression is too deep".into());
        }
        let mut left = if self.take("-") {
            Value::Number(
                self.parse(4, depth + 1)?
                    .number()?
                    .checked_neg()
                    .ok_or("machine negation overflow")?,
            )
        } else if self.take("log2(") {
            let n = self.parse(0, depth + 1)?.number()?;
            if !self.take(")") || n <= 0 || !(n as u64).is_power_of_two() {
                return Err("expected a positive power of two in log2".into());
            }
            Value::Number(i64::from(n.trailing_zeros()))
        } else if let Some(op) = ["sizeof", "alignof", "offsetof"].into_iter().find(|name| {
            self.rest
                .trim_start()
                .strip_prefix(name)
                .is_some_and(|tail| tail.starts_with('('))
        }) {
            let (arg, tail) = self.rest.trim_start()[op.len() + 1..]
                .split_once(')')
                .ok_or_else(|| format!("expected ) after {op}"))?;
            self.rest = tail;
            Value::Number(super::super::place::constant(self.places, op, arg.trim())?)
        } else if self.take("stride(") {
            self.stride()?
        } else if self.take("(") {
            let v = self.parse(0, depth + 1)?;
            if !self.take(")") {
                return Err("expected ) in machine constant".into());
            }
            v
        } else {
            let end = self
                .rest
                .find(|c: char| !c.is_ascii_alphanumeric() && !"_[]".contains(c))
                .unwrap_or(self.rest.len());
            let (key, tail) = self.rest.split_at(end);
            self.rest = tail;
            if let Ok(n) = key.parse::<i64>() {
                Value::Number(n)
            } else if let Some((name, n)) = self.index
                && name == key
            {
                Value::Number(i64::from(n))
            } else if let Some(&value) = self.constants.and_then(|m| m.get(key)) {
                Value::Number(value)
            } else if let Some(&pc) = self.labels.get(key) {
                Value::Address(4 * pc as i64)
            } else {
                return Err(format!(
                    "expected a constant, iteration or local label, saw {key:?}"
                ));
            }
        };
        loop {
            let ops = [("<<", 1), ("+", 2), ("-", 2), ("*", 3)];
            let Some((op, p)) = ops.into_iter().find(|(op, p)| *p >= min && self.take(op)) else {
                break;
            };
            left = left.apply(op, self.parse(p + 1, depth + 1)?)?;
        }
        Ok(left)
    }
}

// The opening parenthesis is mandatory. No unparsed expression is
// forwarded to the assembler and no result can introduce new operands.
#[cfg(test)]
pub(super) fn resolve(text: &str, index: Option<(&str, u32)>, labels: &Labels) -> Result<String> {
    resolve_with(text, index, labels, None, &[])
}

// @ref LLP 0049.019.005#revision — evaluate actuals once in caller scope.
// No argument can introduce a token, resolve an implicit label or splice rows.
pub(super) fn constant(text: &str, constants: &Constants, places: &[Placement]) -> Result<i64> {
    let mut e = Expr {
        places,
        rest: text,
        index: None,
        labels: &Labels::new(),
        constants: Some(constants),
    };
    let n = e.parse(0, 0)?.number()?;
    if !e.rest.trim().is_empty() {
        return Err("unexpected text after constant argument".into());
    }
    Ok(n)
}

// The label table is empty by construction. A label-dependent choice
// could move the label used to decide which code to emit.
pub(super) fn condition(text: &str, places: &[Placement]) -> Result<bool> {
    let mut e = Expr {
        places,
        rest: text
            .strip_suffix(':')
            .ok_or("expected : after comptime if")?,
        index: None,
        labels: &Labels::new(),
        constants: None,
    };
    let left = e.parse(0, 0)?.number()?;
    let op = super::OPS
        .into_iter()
        .find(|op| e.take(op))
        .ok_or("expected comparison in comptime if")?;
    let right = e.parse(0, 0)?.number()?;
    if !e.rest.trim().is_empty() {
        return Err("unexpected text after layout comparison".into());
    }
    super::compare(left, op, right)
}

pub(super) fn resolve_with(
    text: &str,
    index: Option<(&str, u32)>,
    labels: &Labels,
    constants: Option<&Constants>,
    places: &[Placement],
) -> Result<String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("#(") {
        out.push_str(&rest[..=i]);
        let mut e = Expr {
            places,
            rest: &rest[i + 1..],
            index,
            labels,
            constants,
        };
        let n = e.parse(4, 0)?.number()?;
        if !e.rest.is_empty() && !e.rest.starts_with([',', ']']) {
            return Err("unexpected text after machine constant".into());
        }
        out.push_str(&n.to_string());
        rest = e.rest;
    }
    if out.is_empty()
        && text.starts_with("adr ")
        && let Some(i) = rest.find(['-', '+'])
        && rest[i + 1..].starts_with('(')
    {
        let mut e = Expr {
            places,
            rest: &rest[i + 1..],
            index,
            labels,
            constants,
        };
        let n = e.parse(4, 0)?.number()?;
        if !e.rest.is_empty() {
            return Err("unexpected text after label offset".into());
        }
        let n = if rest.as_bytes()[i] == b'-' {
            n.checked_neg().ok_or("label offset overflow")?
        } else {
            n
        };
        return Ok(format!("{}{n:+}", &rest[..i]));
    }
    out.push_str(rest);
    if out.contains(['(', ')']) {
        return Err("expected #(expression) or label+(expression)".into());
    }
    Ok(out)
}
