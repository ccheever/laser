/// Press anchor of a held contact: one row of the list K declares. Rust keeps
/// the vector between calls and lends it; K reads, writes, finds and prints
/// the rows. The function of the same name keeps the tuple constructor.
#[repr(transparent)]
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct AnchorRow(crate::events::GcEventsAnchorRow);

impl Eq for AnchorRow {}

pub(crate) type ContactAnchor = AnchorRow;

#[allow(non_snake_case)]
pub(crate) fn ContactAnchor(player: Player, view: u32, at: [i32; 2]) -> ContactAnchor {
    AnchorRow(crate::events::GcEventsAnchorRow { player: player.0, view, x: at[0], y: at[1] })
}

impl AnchorRow {
    pub(crate) fn at(&self) -> [i32; 2] {
        [self.0.x, self.0.y]
    }
}

/// K's rows behind the vector. Both wrappers are transparent over them.
#[allow(unsafe_code)]
pub(crate) fn anchor_rows(rows: &[ContactAnchor]) -> &[crate::events::GcEventsAnchorRow] {
    // SAFETY: AnchorRow is repr(transparent) over GcEventsAnchorRow.
    unsafe { std::slice::from_raw_parts(rows.as_ptr().cast(), rows.len()) }
}

#[allow(unsafe_code)]
pub(crate) fn anchor_rows_mut(rows: &mut [ContactAnchor]) -> &mut [crate::events::GcEventsAnchorRow] {
    // SAFETY: AnchorRow is repr(transparent) over GcEventsAnchorRow.
    unsafe { std::slice::from_raw_parts_mut(rows.as_mut_ptr().cast(), rows.len()) }
}

/// The Debug text K writes for one row, as the derived impl would.
pub(crate) fn row_text(
    primary: &[crate::events::GcEventsAnchorRow],
    held: &[crate::events::GcEventsHeldRow],
    kind: u32,
    f: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    let mut dst = [0u8; 2048];
    let n = crate::events::gc_events_rows_text(
        primary,
        primary.len() as u32,
        held,
        held.len() as u32,
        kind,
        0,
        f.alternate(),
        &mut dst,
    ).unwrap();
    f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())
}

impl std::fmt::Debug for AnchorRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        row_text(std::slice::from_ref(&self.0), &[], 0, f)
    }
}
