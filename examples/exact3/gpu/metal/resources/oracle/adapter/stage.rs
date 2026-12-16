            #[cfg(debug_assertions)]
            let mut fault = [self.fail_allocation.unwrap_or(0) as u64];
            #[cfg(not(debug_assertions))]
            let mut fault = [0];
            let mut command = [u32::MAX];
            loop {
                let op = gm_resource_registry::gm_resources_admit(
                    kind as u32, !pending.is_empty(), index as u64, &mut fault, &mut command,
                ).unwrap();
                #[cfg(debug_assertions)]
                {
                    self.fail_allocation = std::num::NonZeroUsize::new(fault[0] as usize).map(|n| n.get());
                }
                match op {
                    0 => break,
                    1 => self.finish_pipelines(&mut pending, &mut staged)?,
                    2 => {
                        #[cfg(all(test, debug_assertions, any(target_os = "macos", target_env = "sim")))]
                        if self.seed == tests::Seed::KeepStagedBuffer {
                            self.resources.extend(staged.objects);
                        }
                        return Err(Refusal {
                            command_index: command[0],
                            reason: resource_failure(0),
                        });
                    }
                    3 => return Err(Refusal { command_index: command[0], reason: resource_failure(13) }),
                    _ => unreachable!(),
                }
            }
            let command_index = command[0];
            let fail = |reason: String| Refusal { command_index, reason };
