fn publish_fragments(
    arena: &el::FragmentArena,
    root: el::FragmentId,
    keys: &[(NodeKey, u32)],
    frames: &mut HashMap<u32, Frame>,
) {
    let s = crate::fragment_loan::pack(arena, root, keys);
    let mut dst = vec![0; keys.len() * 20];
    let n = cli_k::cli_layout_fragments(&s, &mut dst).unwrap();
    for row in dst[..usize::try_from(n).expect("invalid fragments")].chunks_exact(20) {
        let number = |i: usize| f32::from_le_bytes(row[i..i + 4].try_into().unwrap());
        frames.insert(
            u32::from_le_bytes(row[..4].try_into().unwrap()),
            Frame {
                x: number(4),
                y: number(8),
                width: number(12),
                height: number(16),
            },
        );
    }
}
