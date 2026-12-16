pub(super) fn layout_batch(
    turn: &mut exact_core::Turn<'_>,
    headers: bool,
    leaving: &[exact_core::SlotId],
    entering: &[exact_core::SlotId],
    mut sizes: impl Iterator<Item = (exact_core::SlotId, Option<(f32, f32)>)>,
) -> Result<(), exact_core::CoreFault> {
    let mut cursor = [0; 2];
    let mut item = None;
    let mut fault = None;
    let mut reply = 0;
    loop {
        let request = native::ffi::cp_session_layout_step(
            headers, leaving.len() as u64, entering.len() as u64, reply, &mut cursor,
        ).unwrap();
        let result = match request {
            0 => return Ok(()),
            1 => {
                item = sizes.next();
                reply = if item.is_some() { 1 } else { 2 };
                continue;
            }
            2 => {
                let (slot, size) = item.take().unwrap();
                turn.set_intrinsic_size(slot, size)
            }
            3 => turn.set_covered(leaving[cursor[1] as usize], false),
            4 => turn.set_covered(entering[cursor[1] as usize], true),
            7 => return Err(fault.take().unwrap()),
            code => panic!("layout request {code}"),
        };
        fault = result.err();
        reply = if fault.is_some() { 3 } else { 1 };
    }
}
