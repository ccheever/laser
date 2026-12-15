use super::{k_values, wire, ComputedStyle, CoreFault, StyleOperand, StyleValue, TokenWork};
use alloc::vec::Vec;
pub(super) struct Declaration(u16, usize, StyleOperand);
pub(super) fn declaration(token: u16, order: usize, operand: StyleOperand) -> Declaration {
    Declaration(token, order, operand)
}
pub(super) fn resolve_tokens(
    local: Vec<Declaration>,
    parent: Option<&ComputedStyle>,
    work: &TokenWork,
) -> Result<Vec<(u16, Option<StyleValue>)>, CoreFault> {
    let mut input = Vec::new();
    input.try_reserve_exact(local.len() * 7)?;
    for (i, d) in local.iter().enumerate() {
        assert_eq!(d.1, i);
        input.push(u32::from(d.0));
        input.extend_from_slice(&wire::operand_words(d.2));
    }
    let old = parent.map_or(&[][..], |p| &p.tokens[..]);
    let mut base = Vec::new();
    base.try_reserve_exact(old.len() * 5)?;
    for &(k, v) in old {
        base.push(k.into());
        base.extend_from_slice(&v.map_or([0; 4], k_values::words));
    }
    let cap = (old.len() + local.len()) * 5;
    let mut dst = Vec::new();
    dst.try_reserve_exact(cap)?;
    dst.resize(cap, 0);
    let mut steps = [0u64; 1];
    let n = wire::result(
        core_k::core_style_tokens_export(&input, &base, &mut dst, &mut steps).unwrap(),
    )?;
    #[cfg(debug_assertions)]
    work.0.set(work.0.get() + steps[0]);
    let mut output = Vec::new();
    output.try_reserve_exact(n / 5)?;
    for t in dst[..n].chunks_exact(5) {
        output.push((
            t[0] as u16,
            (t[1] != 0).then(|| k_values::value(t[1..].try_into().unwrap())),
        ));
    }
    Ok(output)
}
