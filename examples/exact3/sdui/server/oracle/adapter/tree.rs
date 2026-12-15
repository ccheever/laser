// Serialize the enum in declaration order. Child counts and the optional
// fallback flag preserve the input tree, without deciding wire indices.
fn pack_tree(roots: &[ScreenNode]) -> (Vec<u8>, Vec<u64>) {
    use ScreenNode::*;
    let mut pool = vec![];
    let mut rows = vec![];
    let mut todo: Vec<_> = roots.iter().rev().collect();
    let default = StyleSpec::default();
    while let Some(node) = todo.pop() {
        let mut slot_name = None;
        let mut first = "";
        let mut second = "";
        let mut children_slice: &[ScreenNode] = &[];
        let mut fb = None;
        let (kind, st) = match node {
            Column { style, children } => {
                children_slice = children;
                (0, style)
            }
            Row { style, children } => {
                children_slice = children;
                (1, style)
            }
            Card { style, children } => {
                children_slice = children;
                (2, style)
            }
            Text { style, slot, text } => {
                slot_name = slot.as_ref();
                first = text;
                (4, style)
            }
            Kpi {
                style,
                slot,
                label,
                value,
            } => {
                slot_name = slot.as_ref();
                first = label;
                second = value;
                (5, style)
            }
            Button {
                style,
                slot,
                label,
                action,
            } => {
                slot_name = slot.as_ref();
                first = label;
                second = action;
                (6, style)
            }
            Island {
                slot,
                component,
                children,
                fallback,
            } => {
                slot_name = Some(slot);
                first = component;
                children_slice = children;
                fb = fallback.as_deref();
                (128, &default)
            }
            DeferredSlot {
                style,
                slot,
                fallback,
            } => {
                slot_name = Some(slot);
                first = fallback;
                (129, style)
            }
        };
        rows.extend([
            kind,
            children_slice.len() as u64,
            fb.is_some() as u64,
            slot_name.map(|s| span(&mut pool, s)).unwrap_or(u64::MAX),
            span(&mut pool, first),
            span(&mut pool, second),
        ]);
        for name in [
            &st.surface,
            &st.tone,
            &st.emphasis,
            &st.padding,
            &st.gap,
            &st.align,
        ] {
            rows.push(
                name.as_ref()
                    .map(|s| span(&mut pool, s))
                    .unwrap_or(u64::MAX),
            )
        }
        todo.extend(children_slice.iter().rev());
        todo.extend(fb);
    }
    (pool, rows)
}
