pub(crate) fn rebuild_inner(
    &mut self,
    generation: u32,
    format: Option<exact_gpu_device::Format>,
) -> Result<(), Refusal> {
    call!(self, |s| {
        s.ready()?;
        let mut state = ffi::gs_rebuild_start(
            s.generation,
            generation,
            s.seats.len().try_into().unwrap(),
            format.is_some(),
            s.seeded(Seed::RebuildCommitsFirst),
            s.seeded(Seed::RebuildForgetsHeld),
            s.arriving,
            s.arrive.is_some(),
            s.seeded(Seed::RebuildLeavesGateOpen),
        )
        .unwrap();
        let mut failure = None;
        loop {
            match state.effect {
                0 => return Err(refusal::stale_generation()),
                1 | 4 => {
                    s.generation = state.generation;
                    s.pending = vec![];
                }
                2 => s.renderer.as_mut().unwrap().rebuild(state.generation),
                #[cfg(not(target_arch = "wasm32"))]
                3 => {
                    failure = hosted::rebuild_for(
                        s.renderer.as_mut().unwrap(),
                        state.generation,
                        format.unwrap(),
                    )
                    .err()
                }
                5 => s.invalidate_view_work(),
                6 => {
                    let at = state.at as usize;
                    s.make_target(at, s.seats[at].target.index);
                }
                #[cfg(debug_assertions)]
                7 => devices::forget(s),
                8 => {
                    s.arriving = state.gate != 0;
                    return Ok(());
                }
                9 => return Err(failure.unwrap()),
                _ => unreachable!(),
            }
            ffi::gs_rebuild_done(&mut state, failure.is_some()).unwrap();
        }
    })
}
