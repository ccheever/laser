use super::*;
use k_values::{value, words as bits};

pub(super) fn result(r: u64) -> Result<usize, CoreFault> {
    match r >> 32 {
        0 => Ok(r as usize),
        10 => Err(CoreFault::OutOfBounds),
        11 => Err(CoreFault::AllocationRefused),
        15 => Err(MalformedStyle),
        16 => Err(CoreFault::IntegerOverflow),
        19 => Err(CoreFault::BudgetExceeded),
        _ => unreachable!(),
    }
}
pub(super) fn operand_words(op: StyleOperand) -> [u32; 6] {
    let (form, token, v) = match op {
        StyleOperand::Value(v) => (0, 0, Some(v)),
        StyleOperand::Implied(v) => (11, 0, Some(v)),
        StyleOperand::Var { token, fallback } => (10, token, fallback),
    };
    let [t, a, b, c] = v.map_or([0; 4], bits);
    [form, token.into(), t, a, b, c]
}
pub(super) fn words(rules: &[StyleRule]) -> Result<Vec<u32>, CoreFault> {
    let mut dst = Vec::new();
    dst.try_reserve_exact(rules.len().checked_mul(11).ok_or(MalformedStyle)?)?;
    for r in rules {
        let s = r.selector;
        let flags = s.hover as u32
            | (s.focus as u32) << 1
            | (s.last_child as u32) << 2
            | (s.attribute.is_some() as u32) << 3;
        let attr = s.attribute.map_or(0, |(a, b)| a as u32 | (b as u32) << 16);
        dst.extend_from_slice(&[
            r.specificity.into(),
            r.order,
            r.property.0.into(),
            flags,
            attr,
        ]);
        dst.extend_from_slice(&operand_words(r.operand));
    }
    Ok(dst)
}
fn parse(row: &[u32]) -> StyleRule {
    let flags = row[3];
    let selector = Selector {
        hover: flags & 1 != 0,
        focus: flags & 2 != 0,
        last_child: flags & 4 != 0,
        attribute: (flags & 8 != 0).then_some((row[4] as u16, (row[4] >> 16) as u16)),
    };
    let read = || value([row[7], row[8], row[9], row[10]]);
    let operand = match row[5] {
        0 => StyleOperand::Value(read()),
        11 => StyleOperand::Implied(read()),
        10 => StyleOperand::Var {
            token: row[6] as u16,
            fallback: (row[7] != 0).then(read),
        },
        _ => unreachable!(),
    };
    StyleRule {
        specificity: row[0] as u16,
        order: row[1],
        property: StylePropId(row[2] as u16),
        selector,
        operand,
    }
}
pub(super) fn translate(
    compile: bool,
    src: &[u32],
    bytes: &[u8],
    count: usize,
    max_bytes: usize,
    max_rules: usize,
) -> Result<StyleIr, CoreFault> {
    let cap = count.checked_mul(19).ok_or(MalformedStyle)?;
    let mut dst = Vec::new();
    dst.try_reserve_exact(cap)?;
    dst.resize(cap, 0);
    let used = result(
        core_k::core_style_translate(
            compile,
            src,
            bytes,
            max_bytes as u64,
            max_rules as u64,
            &mut dst,
        )
        .unwrap(),
    )?;
    let (r, s) = dst[..used].split_at(count * 11);
    let mut rules = Vec::new();
    rules.try_reserve_exact(count)?;
    rules.extend(r.chunks_exact(11).map(parse));
    let mut subscriptions = Vec::new();
    subscriptions.try_reserve_exact(s.len() / 2)?;
    for e in s.chunks_exact(2) {
        let key = match e[0] {
            0 => Input::Hover,
            1 => Input::Focus,
            2 => Input::Last,
            n => Input::Attribute(n as u16),
        };
        subscriptions.push((key, e[1] as usize));
    }
    Ok(StyleIr {
        rules,
        subscriptions,
    })
}
impl StyleValue {
    pub fn edge_scalar(self) -> Option<u32> {
        let [t, a, _, _] = bits(self);
        let x = core_k::core_style_edge(t, a).unwrap();
        (x != 1 << 63).then_some(x as u32)
    }
}
impl StyleIr {
    pub fn encode(&self) -> Result<Vec<u8>, CoreFault> {
        let src = words(&self.rules)?;
        let mut subs = Vec::new();
        subs.try_reserve_exact(self.subscriptions.len() * 2)?;
        for &(key, i) in &self.subscriptions {
            let k = match key {
                Input::Hover => 0,
                Input::Focus => 1,
                Input::Last => 2,
                Input::Attribute(k) => 65536 + k as u32,
            };
            subs.extend_from_slice(&[k, i as u32]);
        }
        let cap = 12 + self.rules.len() * 32 + self.subscriptions.len() * 8;
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(cap)?;
        bytes.resize(cap, 0);
        let used = result(core_k::core_style_binary(&src, &subs, &mut bytes).unwrap())?;
        bytes.truncate(used);
        Ok(bytes)
    }
    pub(crate) fn validate(input: &[u8]) -> Result<(usize, &[u8]), CoreFault> {
        let status = core_k::core_sir_validate(input, u64::MAX, u64::MAX).unwrap();
        result((status as u64) << 32)?;
        Ok((
            u32::from_le_bytes(input[4..8].try_into().unwrap()) as usize,
            &input[12..],
        ))
    }
    pub fn decode(input: &[u8]) -> Result<Self, CoreFault> {
        Self::decode_bounded(input, usize::MAX, usize::MAX)
    }
    pub fn decode_bounded(
        input: &[u8],
        max_bytes: usize,
        max_rules: usize,
    ) -> Result<Self, CoreFault> {
        let status = core_k::core_sir_validate(input, max_bytes as u64, max_rules as u64).unwrap();
        result((status as u64) << 32)?;
        let n = u32::from_le_bytes(input[4..8].try_into().unwrap()) as usize;
        translate(false, &[], input, n, max_bytes, max_rules)
    }
    pub fn decode_sandboxed(input: &[u8]) -> Result<Self, CoreFault> {
        Self::decode_bounded(input, 16384, 64)
    }
}
#[cfg(test)]
fn write_value(out: &mut Vec<u8>, v: StyleValue) {
    let [tag, a, b, c] = bits(v);
    let mut buf = [0; 11];
    let n = core_k::core_sir_put_value(tag, a, b, c, &mut buf).unwrap();
    out.extend_from_slice(&buf[..n as usize]);
}
#[cfg(test)]
fn read_value(tag: u8, input: &mut &[u8]) -> Result<StyleValue, CoreFault> {
    let mut dst = [0; 4];
    let n = core_k::core_sir_parse_value(tag.into(), input, &mut dst).unwrap();
    if n == 0 {
        return Err(MalformedStyle);
    }
    *input = &input[n as usize - 1..];
    Ok(value(dst))
}
