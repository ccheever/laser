use exact_route::ColumnRect;
use exact_scene::{Entry, Snapshot};

fn pair(a: u32, b: u32) -> u64 {
    u64::from(a) | (u64::from(b) << 32)
}

fn columns(cols: &[ColumnRect]) -> Vec<u32> {
    cols.iter()
        .flat_map(|c| [c.column.into(), c.x_px, c.width_px, c.visible.into()])
        .collect()
}

fn words(rows: &[EntryDeltaRow]) -> Vec<u64> {
    rows.iter()
        .flat_map(|r| {
            [
                r.visit,
                pair(r.node_id, r.outlet),
                pair(r.col_x.to_bits(), r.col_w.to_bits()),
                pair(r.order, r.modal_group),
                u64::from(r.column)
                    | u64::from(r.presentation) << 8
                    | u64::from(r.selected) << 16
                    | u64::from(r.back_guarded) << 17
                    | u64::from(r.is_back_top) << 19
                    | u64::from(r.is_back_incoming) << 20,
            ]
        })
        .collect()
}

fn scene_rows(snapshot: &Snapshot) -> Vec<u64> {
    snapshot
        .rows::<Entry>()
        .values()
        .flat_map(|(e, _)| {
            #[cfg(exact_native)]
            let selected = e.presented_stack;
            #[cfg(not(exact_native))]
            let selected = 0u32;
            [
                e.visit,
                pair(e.node, e.outlet),
                pair(e.order, e.column),
                pair(e.modal_group, e.presentation),
                u64::from(selected),
            ]
        })
        .collect()
}
