use crate::bake::BakeFrame;
pub fn pack(frames: &[BakeFrame], key: u32) -> Vec<u8> {
    let mut loan = key.to_le_bytes().to_vec();
    for frame in frames {
        let row = match frame {
            BakeFrame::ComponentUse {
                def_id, slot_arm, ..
            } => [1, *def_id, slot_arm.map_or(u32::MAX, |a| a.0)],
            _ => [0, 0, 0],
        };
        loan.extend(row.into_iter().flat_map(u32::to_le_bytes));
    }
    loan
}
