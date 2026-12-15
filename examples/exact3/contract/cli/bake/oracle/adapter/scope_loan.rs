use crate::bake::BakeFrame;
pub fn pack(frames: &[BakeFrame], op: u32, key: u32) -> Vec<u8> {
    let mut b = vec![op, key, frames.len().try_into().unwrap()];
    for frame in frames.iter().rev() {
        let (tag, region, index, mut args) = match frame {
            BakeFrame::When { region, .. } => (0, *region, 0, vec![]),
            BakeFrame::Row { region, index, .. } => {
                (1, *region, u32::try_from(*index).unwrap(), vec![])
            }
            BakeFrame::Bound { region, .. } => (2, *region, 0, vec![]),
            BakeFrame::ComponentUse {
                carrier_region,
                args,
                ..
            } => (3, *carrier_region, 0, args.keys().copied().collect()),
        };
        let mut slots: Vec<_> = frame.slots().keys().copied().collect();
        slots.sort_unstable();
        args.sort_unstable();
        b.extend([
            tag,
            region,
            index,
            slots.len().try_into().unwrap(),
            args.len().try_into().unwrap(),
        ]);
        b.extend(slots);
        b.extend(args);
    }
    b.into_iter().flat_map(u32::to_le_bytes).collect()
}
