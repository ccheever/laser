                    let flush = gm_resource_registry::gm_resources_enqueue(
                        &mut pending.batch, &mut pending.jobs, &mut pending.ready, command_index, id,
                        prepared.is_err(), prepared.as_ref().is_ok_and(|p| p.depth.is_some()),
                    ).unwrap();
                    pending.loans[pending.batch.slot as usize] = Some(prepared);
                    if flush {
