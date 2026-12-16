            let fail = |reason: String| Refusal {
                command_index: index as u32,
                reason,
            };
            #[cfg(debug_assertions)]
            let mut fault = [self.fail_allocation.unwrap_or(0) as u64];
            #[cfg(not(debug_assertions))]
            let mut fault = [0];
            loop {
                let op = gm_resources::gm_resources_stage(kind as u32, !pending.is_empty(), &mut fault).unwrap();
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
                        return Err(fail("injected allocation failure".into()));
                    }
                    _ => unreachable!(),
                }
            }
