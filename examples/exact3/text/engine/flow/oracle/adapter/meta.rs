fn flow_meta(item: &Item, styles: &[TextStyle]) -> [u32; 8] {
    use ItemKind::*;
    let (kind, flag, index, generation) = match &item.kind {
        Text => (0, false, 0, 0),
        InlineBoxStart { node, paint_only, .. } => (1, *paint_only, node.index, node.generation),
        InlineBoxEnd { node, .. } => (2, false, node.index, node.generation),
        EmptyInline { decorated } => (3, *decorated, 0, 0),
        AtomicInline { out_of_flow, .. } => (4, *out_of_flow, 0, 0),
        ForcedBreak => (5, false, 0, 0),
        Tab => (6, false, 0, 0),
        SoftHyphen => (7, false, 0, 0),
        BidiControl(_) => (8, false, 0, 0),
    };
    let mode = if item.bytes.is_empty() { 0 } else { styles[item.style].white_space as u32 };
    [kind, flag as u32, mode, item.style.try_into().unwrap(), item.source.start.try_into().unwrap(),
     item.source.end.try_into().unwrap(), index, generation]
}
