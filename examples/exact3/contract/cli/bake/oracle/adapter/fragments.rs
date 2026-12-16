fn publish_fragments(
    arena: &el::FragmentArena,
    root: el::FragmentId,
    keys: &[(NodeKey, u32)],
    frames: &mut super::Projection,
) {
    let s = crate::fragment_loan::pack(arena, root, keys);
    let mut dst = vec![0; keys.len() * 20];
    let n = cli_k::cli_layout_fragments(&s, &mut dst).unwrap();
    frames.edit(7, 0, &dst[..usize::try_from(n).expect("invalid fragments")]);
}
