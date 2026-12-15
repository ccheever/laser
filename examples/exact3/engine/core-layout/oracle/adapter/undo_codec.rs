type Row = [u32; 8];
type Hold = Option<Box<NodeMeta>>;

fn code(b: Option<(bool, Solver)>) -> u32 {
    b.map_or(0, |(native, solver)| {
        1 + (solver as u32) * 2 + u32::from(native)
    })
}
fn button(b: u32) -> Option<(bool, Solver)> {
    use Solver::*;
    let i = b.checked_sub(1)?;
    Some((
        i & 1 != 0,
        [Block, Flex, Grid, Table, Sticky, Columns, Shapes, Balance][(i / 2) as usize],
    ))
}

fn encode_record(item: DriverUndo) -> (Row, Hold) {
    use DriverUndo::*;
    let short = |tag, slot: SlotId| [tag, slot.slot, slot.generation, 0, 0, 0, 0, 0];
    match item {
        Insert {
            slot,
            key,
            was_root,
            was_abs,
        } => {
            let mut r = short(0, slot);
            r[5] = u32::from(was_root) * 2 + u32::from(was_abs) * 4;
            if let Some(k) = key {
                r[3] = k.index;
                r[4] = k.generation;
                r[5] += 1;
            }
            (r, None)
        }
        Meta { slot, old } => (short(1, slot), Some(old)),
        Remove {
            slot,
            old,
            root_at,
            was_abs,
            old_button,
        } => {
            let mut r = short(2, slot);
            r[5] = u32::from(was_abs) * 4 + u32::from(root_at.is_some()) * 8;
            let pos = root_at.unwrap_or(0) as u64;
            r[3] = (pos >> 32) as u32;
            r[6] = pos as u32;
            r[7] = code(old_button);
            (r, Some(old))
        }
        RootAdded(s) => (short(3, s), None),
        RootRemoved { slot, at } => {
            let mut r = short(4, slot);
            r[3] = ((at as u64) >> 32) as u32;
            r[6] = at as u32;
            (r, None)
        }
        AbsAdded(s) => (short(5, s), None),
        AbsRemoved(s) => (short(6, s), None),
        ButtonChanged { key: k, old } => ([7, 0, 0, k.index, k.generation, 0, 0, code(old)], None),
        Keyed(k) => ([8, 0, 0, k.index, k.generation, 0, 0, 0], None),
    }
}
fn decode_record(r: Row, hold: Hold) -> DriverUndo {
    use DriverUndo::*;
    let slot = SlotId {
        slot: r[1],
        generation: r[2],
    };
    let key = NodeKey {
        index: r[3],
        generation: r[4],
    };
    let was_abs = r[5] & 4 != 0;
    let at = (u64::from(r[3]) << 32 | u64::from(r[6])) as usize;
    match r[0] {
        0 => Insert {
            slot,
            key: (r[5] & 1 != 0).then_some(key),
            was_root: r[5] & 2 != 0,
            was_abs,
        },
        1 => Meta {
            slot,
            old: hold.unwrap(),
        },
        2 => Remove {
            slot,
            old: hold.unwrap(),
            root_at: (r[5] & 8 != 0).then_some(at),
            was_abs,
            old_button: button(r[7]),
        },
        3 => RootAdded(slot),
        4 => RootRemoved { slot, at },
        5 => AbsAdded(slot),
        6 => AbsRemoved(slot),
        7 => ButtonChanged {
            key,
            old: button(r[7]),
        },
        8 => Keyed(key),
        _ => unreachable!(),
    }
}
