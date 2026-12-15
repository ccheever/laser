let d = p_header(
    node,
    s,
    space,
    key.is_some(),
    info,
    kids.len(),
    pf,
    provisional,
    ctx,
    cold,
    budget,
);
let mut q = [0; 21];
flex_k::fx_p_head(&d, false, &mut q).unwrap();
if q[0] == 0 {
    return None;
}
let (old_h, old_bl, mut list) = ctx
    .arena
    .with(pf, |f| (f.size.height, f.baselines, f.children.clone()));
while q[0] == 1 {
    let i = q[1] as usize;
    let row = p_identity(ctx, cold, kids[i], list.get(i)?.fragment);
    let clean = flex_k::fx_p_clean(&row).unwrap();
    flex_k::fx_p_head(&d, clean, &mut q).unwrap();
}
if q[0] == 0 {
    return None;
}
if q[0] == 2 {
    cold.mark_transient_decline();
    return None;
}
let a = q[7] as usize;
let basis = [Some(u(q[15])), None];
let m = ContainerMetrics {
    a,
    b: 1 - a,
    c_pad: core::array::from_fn(|i| u(q[8 + i])),
    c_border: s.border,
    c_edges: [u(q[12]), u(q[13])],
    c_min: [u(q[16]), u(q[13])],
    c_max: [(q[18] != 0).then_some(u(q[17])), None],
    c_inner: basis,
    c_definite: [true, false],
    fit_offer: None,
    col_max_content: false,
    c_gap: [ZERO; 2],
    item_basis: basis,
    sole_flex: None,
    abs_count: 0,
};
let prev_serial = if q[19] != 0 {
    cold.prev_serial(node)
} else {
    None
};
let dirty: [usize; 4] = core::array::from_fn(|i| q[3 + i] as usize);
let key = if q[20] != 0 { key } else { None };
match q[0] {
    3 => patch_column_flex(
        node,
        s,
        space,
        key,
        info,
        kids,
        provisional,
        ctx,
        cold,
        budget,
        depth,
        &m,
        u(q[14]),
        old_h,
        old_bl,
        &mut list,
        &dirty[..q[2] as usize],
        prev_serial,
    ),
    4 => patch_row_wrap_flex(
        node,
        s,
        space,
        key,
        info,
        kids,
        provisional,
        ctx,
        cold,
        budget,
        depth,
        &m,
        u(q[14]),
        old_h,
        old_bl,
        &mut list,
        dirty[0],
        prev_serial,
    ),
    _ => unreachable!(),
}
